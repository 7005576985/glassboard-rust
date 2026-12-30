package com.glassboard.ime

import android.content.Context
import java.io.BufferedReader
import java.io.InputStreamReader
import java.io.OutputStreamWriter
import java.net.HttpURLConnection
import java.net.URL
import java.util.concurrent.Executors

/**
 * Lightweight zero-dependency Gemini API client for Rambler cleanup and
 * AI Writing Tools. Reads the API key from SharedPreferences or
 * `BuildConfig.GEMINI_API_KEY` (supplied via `local.properties` or env).
 */
class GeminiClient(private val context: Context) {

    private val executor = Executors.newSingleThreadExecutor()

    private fun resolveApiKey(): String {
        val prefs = context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
        val saved = prefs.getString(KEY_API_KEY, "")?.trim().orEmpty()
        return saved.ifEmpty { BuildConfig.GEMINI_API_KEY.trim() }
    }

    fun isConfigured(): Boolean = resolveApiKey().isNotEmpty()

    fun saveApiKey(apiKey: String) {
        context.getSharedPreferences(PREFS_NAME, Context.MODE_PRIVATE)
            .edit()
            .putString(KEY_API_KEY, apiKey.trim())
            .apply()
    }

    fun generateAsync(
        systemInstruction: String,
        userText: String,
        model: String = DEFAULT_MODEL,
        onResult: (Result<String>) -> Unit,
    ) {
        val apiKey = resolveApiKey()
        if (apiKey.isEmpty()) {
            onResult(Result.failure(IllegalStateException("Set GEMINI_API_KEY in local.properties or Settings.")))
            return
        }
        executor.execute {
            var conn: HttpURLConnection? = null
            try {
                val url = URL("https://generativelanguage.googleapis.com/v1beta/models/$model:generateContent")
                conn = (url.openConnection() as HttpURLConnection).apply {
                    requestMethod = "POST"
                    connectTimeout = 8000
                    readTimeout = 15000
                    doOutput = true
                    setRequestProperty("Content-Type", "application/json; charset=UTF-8")
                    setRequestProperty("x-goog-api-key", apiKey)
                }
                val payload = buildJsonPayload(systemInstruction, userText)
                OutputStreamWriter(conn.outputStream, Charsets.UTF_8).use { writer ->
                    writer.write(payload)
                    writer.flush()
                }
                val code = conn.responseCode
                val stream = if (code in 200..299) conn.inputStream else conn.errorStream
                val body = BufferedReader(InputStreamReader(stream, Charsets.UTF_8)).use { it.readText() }
                if (code !in 200..299) {
                    onResult(Result.failure(RuntimeException("Gemini HTTP $code: ${body.take(180)}")))
                    return@execute
                }
                val extracted = extractFirstText(body)
                if (extracted != null) {
                    onResult(Result.success(extracted))
                } else {
                    onResult(Result.failure(RuntimeException("Empty Gemini response")))
                }
            } catch (t: Throwable) {
                onResult(Result.failure(t))
            } finally {
                conn?.disconnect()
            }
        }
    }

    private fun jsonEscape(value: String): String {
        val sb = StringBuilder(value.length + 8)
        for (ch in value) {
            when (ch) {
                '"' -> sb.append("\\\"")
                '\\' -> sb.append("\\\\")
                '\n' -> sb.append("\\n")
                '\r' -> sb.append("\\r")
                '\t' -> sb.append("\\t")
                else -> sb.append(ch)
            }
        }
        return sb.toString()
    }

    private fun buildJsonPayload(systemInstruction: String, userText: String): String {
        val sys = jsonEscape(systemInstruction.trim())
        val usr = jsonEscape(userText.trim())
        return """{"system_instruction":{"parts":[{"text":"$sys"}]},"contents":[{"role":"user","parts":[{"text":"$usr"}]}],"generationConfig":{"temperature":0.2,"maxOutputTokens":512}}"""
    }

    private fun extractFirstText(json: String): String? {
        val key = json.indexOf("\"text\"")
        if (key < 0) return null
        val colon = json.indexOf(':', key + 6)
        if (colon < 0) return null
        val startQuote = json.indexOf('"', colon + 1)
        if (startQuote < 0) return null
        val out = StringBuilder()
        var i = startQuote + 1
        while (i < json.length) {
            val ch = json[i]
            if (ch == '\\' && i + 1 < json.length) {
                when (val esc = json[i + 1]) {
                    '"' -> out.append('"')
                    '\\' -> out.append('\\')
                    'n' -> out.append('\n')
                    'r' -> out.append('\r')
                    't' -> out.append('\t')
                    '/' -> out.append('/')
                    else -> out.append(esc)
                }
                i += 2
            } else if (ch == '"') {
                return out.toString().trim()
            } else {
                out.append(ch)
                i++
            }
        }
        return null
    }

    companion object {
        const val PREFS_NAME = "glassboard_prefs"
        const val KEY_API_KEY = "gemini_api_key"
        const val DEFAULT_MODEL = "gemini-2.5-flash"
    }
}
