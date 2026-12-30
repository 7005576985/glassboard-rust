package com.glassboard.ime

/**
 * Thin Kotlin bridge to the Rust `glassboard_core` native library (`libglassboard_core.so`).
 * All keyboard state, layouts, offline suggestions, clipboard history, and glassmorphism
 * design tokens are owned by Rust.
 */
object RustEngineBridge {
    private var nativeLoaded: Boolean = false

    init {
        nativeLoaded = try {
            System.loadLibrary("glassboard_core")
            true
        } catch (_: UnsatisfiedLinkError) {
            false
        }
    }

    fun isNativeLoaded(): Boolean = nativeLoaded

    external fun nativeCreateEngine(): Long
    external fun nativeDestroyEngine(handle: Long)
    external fun nativePressKey(handle: Long, keyId: String): String
    external fun nativeThemeJson(handle: Long): String
    external fun nativeSuggestionsJson(handle: Long, limit: Int): String
    external fun nativeIsShiftActive(handle: Long): Boolean
    external fun nativeRamblerToggleVerbatim(handle: Long): Boolean
    external fun nativeRamblerCleanup(handle: Long, rawText: String): String
    external fun nativeRamblerConfigJson(handle: Long): String
    external fun nativeWritingToolsConfigJson(handle: Long): String
    external fun nativeWritingToolsPrompt(handle: Long, toneId: Int, text: String): String
    external fun nativeWritingToolsProofread(text: String): String
}
