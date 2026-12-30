package com.glassboard.ime

import android.content.Context
import android.content.Intent
import android.os.Bundle
import android.speech.RecognitionListener
import android.speech.RecognizerIntent
import android.speech.SpeechRecognizer

/**
 * Wraps Android's native `SpeechRecognizer` and reports normalized RMS audio
 * levels to drive the pulsing Liquid Glass Rambler voice popup.
 */
class RamblerVoiceController(
    private val context: Context,
    private val onRmsLevel: (Float) -> Unit,
    private val onTranscript: (String) -> Unit,
    private val onStateChanged: (Boolean) -> Unit,
) {
    private var recognizer: SpeechRecognizer? = null
    private var listening = false

    fun isListening(): Boolean = listening

    fun toggle() {
        if (listening) stop() else start()
    }

    fun start() {
        if (listening || !SpeechRecognizer.isRecognitionAvailable(context)) return
        if (recognizer == null) {
            recognizer = SpeechRecognizer.createSpeechRecognizer(context).apply {
                setRecognitionListener(object : RecognitionListener {
                    override fun onReadyForSpeech(params: Bundle?) {
                        listening = true
                        onStateChanged(true)
                    }
                    override fun onBeginningOfSpeech() {}
                    override fun onRmsChanged(rmsdB: Float) {
                        val norm = ((rmsdB + 2f) / 12f).coerceIn(0f, 1f)
                        onRmsLevel(norm)
                    }
                    override fun onBufferReceived(buffer: ByteArray?) {}
                    override fun onEndOfSpeech() {
                        listening = false
                        onStateChanged(false)
                    }
                    override fun onError(error: Int) {
                        listening = false
                        onStateChanged(false)
                    }
                    override fun onResults(results: Bundle?) {
                        listening = false
                        onStateChanged(false)
                        val text = results
                            ?.getStringArrayList(SpeechRecognizer.RESULTS_RECOGNITION)
                            ?.firstOrNull()
                            .orEmpty()
                        if (text.isNotEmpty()) onTranscript(text)
                    }
                    override fun onPartialResults(partialResults: Bundle?) {}
                    override fun onEvent(eventType: Int, params: Bundle?) {}
                })
            }
        }
        val intent = Intent(RecognizerIntent.ACTION_RECOGNIZE_SPEECH).apply {
            putExtra(RecognizerIntent.EXTRA_LANGUAGE_MODEL, RecognizerIntent.LANGUAGE_MODEL_FREE_FORM)
            putExtra(RecognizerIntent.EXTRA_PARTIAL_RESULTS, false)
        }
        listening = true
        onStateChanged(true)
        recognizer?.startListening(intent)
    }

    fun stop() {
        listening = false
        onStateChanged(false)
        recognizer?.stopListening()
    }

    fun destroy() {
        recognizer?.destroy()
        recognizer = null
        listening = false
    }
}
