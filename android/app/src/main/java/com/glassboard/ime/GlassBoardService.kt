package com.glassboard.ime

import android.graphics.Color
import android.graphics.drawable.ColorDrawable
import android.inputmethodservice.InputMethodService
import android.os.Build
import android.view.KeyEvent
import android.view.View
import android.view.WindowManager

/**
 * Android InputMethodService backed by Rust (`libglassboard_core.so`),
 * user-supplied Gemini API key (`GeminiClient`), native `SpeechRecognizer`
 * (`RamblerVoiceController`), and Dimensity 7025 Ultra–tuned 120 Hz blur.
 */
class GlassBoardService : InputMethodService(), GlassKeyboardView.KeyListener {

    private var rustEngineHandle: Long = 0L
    private lateinit var geminiClient: GeminiClient
    private var voiceController: RamblerVoiceController? = null
    private var keyboardView: GlassKeyboardView? = null

    override fun onCreate() {
        super.onCreate()
        geminiClient = GeminiClient(this)
        if (RustEngineBridge.isNativeLoaded()) {
            rustEngineHandle = RustEngineBridge.nativeCreateEngine()
        }
        voiceController = RamblerVoiceController(
            context = this,
            onRmsLevel = { level -> keyboardView?.setVoiceRms(level) },
            onStateChanged = { active -> keyboardView?.setVoiceState(active) },
            onTranscript = { raw -> handleRamblerTranscript(raw) },
        )
    }

    override fun onDestroy() {
        voiceController?.destroy()
        voiceController = null
        if (rustEngineHandle != 0L) {
            RustEngineBridge.nativeDestroyEngine(rustEngineHandle)
            rustEngineHandle = 0L
        }
        super.onDestroy()
    }

    override fun onCreateInputView(): View {
        applyGlassBlurIfSupported()
        return GlassKeyboardView(this, this).also { keyboardView = it }
    }

    /**
     * Uses 22dp blur-behind radius on Android 12+ so MediaTek Dimensity 7025 Ultra
     * (IMG BXM-8-256 GPU) sustains smooth 120 Hz rendering without frame drops.
     */
    private fun applyGlassBlurIfSupported() {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.S) return
        val w = window?.window ?: return
        val blurPx = (22f * resources.displayMetrics.density).toInt()
        w.attributes = w.attributes.apply {
            flags = flags or WindowManager.LayoutParams.FLAG_BLUR_BEHIND
            blurBehindRadius = blurPx
        }
        w.setBackgroundDrawable(ColorDrawable(Color.TRANSPARENT))
    }

    override fun onCommitText(text: String) {
        currentInputConnection?.commitText(text, 1)
    }

    override fun onBackspace() {
        currentInputConnection?.sendKeyEvent(KeyEvent(KeyEvent.ACTION_DOWN, KeyEvent.KEYCODE_DEL))
        currentInputConnection?.sendKeyEvent(KeyEvent(KeyEvent.ACTION_UP, KeyEvent.KEYCODE_DEL))
    }

    override fun onAction() {
        currentInputConnection?.performEditorAction(
            currentInputEditorInfo?.imeOptions?.and(0xFF) ?: 0,
        )
    }

    override fun onRamblerMicPressed() {
        voiceController?.toggle()
    }

    private fun handleRamblerTranscript(raw: String) {
        val localCleaned = if (rustEngineHandle != 0L) {
            RustEngineBridge.nativeRamblerCleanup(rustEngineHandle, raw)
        } else {
            raw.trim()
        }
        if (!geminiClient.isConfigured()) {
            onCommitText("$localCleaned ")
            return
        }
        geminiClient.generateAsync(
            systemInstruction = "Clean up stutters, filler words (um, uh, ah), and self-corrections while preserving intended meaning and adding natural punctuation. Return only the cleaned text.",
            userText = raw,
        ) { result ->
            val finalText = result.getOrElse { localCleaned }
            keyboardView?.post { onCommitText("$finalText ") }
        }
    }

    override fun onWritingToolSelected(toneId: Int) {
        val ic = currentInputConnection ?: return
        val selected = ic.getSelectedText(0)?.toString().orEmpty()
        val target = selected.ifEmpty {
            ic.getTextBeforeCursor(500, 0)?.toString().orEmpty()
        }
        if (target.isBlank()) return

        val instruction = when (toneId) {
            1 -> "Rewrite in a clear, polite, professional tone. Return only the rewritten text."
            2 -> "Rewrite in a relaxed, friendly, casual tone. Return only the rewritten text."
            3 -> "Rewrite more concisely while keeping the key point. Return only the rewritten text."
            4 -> "Rewrite with a warmer, more expressive tone. Return only the rewritten text."
            else -> "Fix spelling, grammar, and punctuation without changing meaning. Return only the corrected text."
        }
        geminiClient.generateAsync(instruction, target) { result ->
            val replacement = result.getOrElse {
                if (rustEngineHandle != 0L) RustEngineBridge.nativeWritingToolsProofread(target) else return@generateAsync
            }
            keyboardView?.post {
                if (selected.isNotEmpty()) {
                    ic.commitText(replacement, 1)
                } else {
                    ic.deleteSurroundingText(target.length, 0)
                    ic.commitText(replacement, 1)
                }
            }
        }
    }

    override fun onToolbarItem(id: String) {
        // Handle non-AI toolbar taps (clipboard history, settings, themes)
    }
}
