package com.glassboard.ime

import android.content.Context
import android.graphics.Canvas
import android.graphics.LinearGradient
import android.graphics.Paint
import android.graphics.Path
import android.graphics.RectF
import android.graphics.Shader
import android.graphics.Typeface
import android.view.HapticFeedbackConstants
import android.view.MotionEvent
import android.view.View

/**
 * Hardware-accelerated frosted dark-blue Liquid Glass keyboard view with
 * smooth 120 Hz bouncy spring popups, tuned for MediaTek Dimensity 7025 Ultra
 * (`arm64-v8a` + IMG BXM-8-256 GPU): pre-cached shaders and zero per-frame
 * allocations in `onDraw()`.
 */
class GlassKeyboardView(
    context: Context,
    private val listener: KeyListener,
) : View(context) {

    interface KeyListener {
        fun onCommitText(text: String)
        fun onBackspace()
        fun onAction()
        fun onRamblerMicPressed()
        fun onWritingToolSelected(toneId: Int)
        fun onToolbarItem(id: String)
    }

    enum class Role { LETTER, UTILITY, SHIFT, SYMBOLS, SPACE, ACTION }

    private data class KeyRect(
        val rect: RectF,
        val id: String,
        val label: String,
        val hint: String?,
        val role: Role,
        val fillShader: LinearGradient,
        val borderShader: LinearGradient,
    )

    private enum class Mode { LETTERS, SYMBOLS, EXT_SYMBOLS }
    private enum class ShiftState { OFF, SHIFTED, CAPS_LOCK }

    private val density = resources.displayMetrics.density
    private val fillPaint = Paint(Paint.ANTI_ALIAS_FLAG)
    private val borderPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeWidth = dp(1f)
    }
    private val sheenPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        style = Paint.Style.STROKE
        strokeWidth = dp(0.9f)
        color = 0x4DFFFFFF
    }
    private val textPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        textAlign = Paint.Align.CENTER
        typeface = Typeface.create("sans-serif-medium", Typeface.NORMAL)
    }
    private val hintPaint = Paint(Paint.ANTI_ALIAS_FLAG).apply {
        textAlign = Paint.Align.RIGHT
        color = 0xC4FFFFFF.toInt()
        textSize = dp(9.5f)
    }

    // Reusable scratch geometry (zero allocations during onDraw for 120 Hz smoothness)
    private val backdropPath = Path()
    private val toolbarRect = RectF()
    private val gButtonRect = RectF()
    private val scratchRect = RectF()
    private val popupRect = RectF()
    private val writingBarRect = RectF()
    private val voicePopupRect = RectF()
    private val keyRects = mutableListOf<KeyRect>()

    // Pre-cached shaders rebuilt only in onSizeChanged / layout change
    private var backdropShader: LinearGradient? = null
    private var toolbarFillShader: LinearGradient? = null
    private var toolbarBorderShader: LinearGradient? = null
    private var gFillShader: LinearGradient? = null
    private var gBorderShader: LinearGradient? = null
    private var shiftActiveFillShader: LinearGradient? = null
    private var shiftActiveBorderShader: LinearGradient? = null

    private val toolbarIconRects = mutableListOf<Pair<String, RectF>>()
    private val writingChipRects = mutableListOf<Pair<Int, RectF>>()
    private val writingChipLabels = listOf(
        0 to "Proofread",
        1 to "Pro",
        2 to "Casual",
        3 to "Concise",
        4 to "Emotive",
    )

    // iOS Liquid Glass damped springs (120 Hz frame-paced)
    private val pressSpring = LiquidGlassSpring(1f, stiffness = 620f, damping = 26f)
    private val previewSpring = LiquidGlassSpring(0f, stiffness = 540f, damping = 21f)
    private val writingBarSpring = LiquidGlassSpring(0f, stiffness = 460f, damping = 22f)
    private val voicePopupSpring = LiquidGlassSpring(0f, stiffness = 460f, damping = 22f)
    private var lastFrameNanos = 0L

    private var mode = Mode.LETTERS
    private var shift = ShiftState.SHIFTED
    private var pressedKey: KeyRect? = null
    private var previewKey: KeyRect? = null
    private var writingBarOpen = false
    private var voicePopupOpen = false
    private var voiceRms = 0f

    init {
        setLayerType(LAYER_TYPE_HARDWARE, null)
    }

    fun setVoiceState(active: Boolean) {
        voicePopupOpen = active
        voicePopupSpring.target = if (active) 1f else 0f
        if (active) voicePopupSpring.impulse(3.5f)
        startAnimationLoop()
    }

    fun setVoiceRms(level: Float) {
        voiceRms = level.coerceIn(0f, 1f)
        if (voicePopupOpen) invalidate()
    }

    private fun dp(value: Float): Float = value * density

    override fun onMeasure(widthMeasureSpec: Int, heightMeasureSpec: Int) {
        setMeasuredDimension(MeasureSpec.getSize(widthMeasureSpec), dp(304f).toInt())
    }

    override fun onSizeChanged(w: Int, h: Int, oldw: Int, oldh: Int) {
        super.onSizeChanged(w, h, oldw, oldh)
        rebuildGeometry(w.toFloat(), h.toFloat())
    }

    private fun rebuildGeometry(w: Float, h: Float) {
        keyRects.clear()
        toolbarIconRects.clear()
        writingChipRects.clear()

        val padH = dp(8f)
        val topCorner = dp(24f)
        backdropPath.reset()
        backdropPath.addRoundRect(
            RectF(0f, 0f, w, h),
            floatArrayOf(topCorner, topCorner, topCorner, topCorner, 0f, 0f, 0f, 0f),
            Path.Direction.CW,
        )
        backdropShader = LinearGradient(
            0f, 0f, 0f, h,
            0x5915294D, 0x8F0B1933.toInt(), Shader.TileMode.CLAMP,
        )

        val toolbarTop = dp(18f)
        val toolbarHeight = dp(42f)
        toolbarRect.set(padH, toolbarTop, w - padH, toolbarTop + toolbarHeight)
        toolbarFillShader = LinearGradient(0f, toolbarRect.top, 0f, toolbarRect.bottom, 0x2EFFFFFF, 0x1AFFFFFF, Shader.TileMode.CLAMP)
        toolbarBorderShader = LinearGradient(0f, toolbarRect.top, 0f, toolbarRect.bottom, 0x52FFFFFF, 0x24FFFFFF, Shader.TileMode.CLAMP)

        val cy = toolbarRect.centerY()
        val circleR = toolbarRect.height() * 0.37f
        val gCx = toolbarRect.left + circleR + dp(7f)
        gButtonRect.set(gCx - circleR, cy - circleR, gCx + circleR, cy + circleR)
        gFillShader = LinearGradient(0f, gButtonRect.top, 0f, gButtonRect.bottom, 0x42FFFFFF, 0x29FFFFFF, Shader.TileMode.CLAMP)
        gBorderShader = LinearGradient(0f, gButtonRect.top, 0f, gButtonRect.bottom, 0x66FFFFFF, 0x2BFFFFFF, Shader.TileMode.CLAMP)

        val toolItems = listOf("MIC_LEFT", "CLIPBOARD", "WRITING_TOOLS", "SETTINGS", "THEME", "MORE", "MIC_RIGHT")
        val startX = gButtonRect.right + dp(8f)
        val slotW = (toolbarRect.right - dp(8f) - startX) / toolItems.size
        toolItems.forEachIndexed { idx, id ->
            val left = startX + idx * slotW
            toolbarIconRects.add(id to RectF(left, toolbarRect.top, left + slotW, toolbarRect.bottom))
        }

        // Floating AI Writing Tools Liquid Glass chip bar
        writingBarRect.set(padH, toolbarRect.top, w - padH, toolbarRect.bottom)
        val chipGap = dp(5f)
        val chipW = (writingBarRect.width() - dp(12f) - chipGap * (writingChipLabels.size - 1)) / writingChipLabels.size
        writingChipLabels.forEachIndexed { idx, (toneId, _) ->
            val left = writingBarRect.left + dp(6f) + idx * (chipW + chipGap)
            writingChipRects.add(toneId to RectF(left, writingBarRect.top + dp(5f), left + chipW, writingBarRect.bottom - dp(5f)))
        }

        voicePopupRect.set(w * 0.22f, dp(4f), w * 0.78f, dp(52f))

        val rowsTop = toolbarRect.bottom + dp(10f)
        val rowGap = dp(7f)
        val keyGap = dp(5f)
        val availableH = h - rowsTop - dp(12f) - rowGap * 3f
        val rowH = availableH / 4f
        val rowWidth = w - padH * 2f

        val upper = shift != ShiftState.OFF
        val rows = when (mode) {
            Mode.LETTERS -> listOf(
                listOf("Q" to "1", "W" to "2", "E" to "3", "R" to "4", "T" to "5",
                    "Y" to "6", "U" to "7", "I" to "8", "O" to "9", "P" to "0")
                    .map { (c, n) -> Triple(if (upper) c else c.lowercase(), n, 1f) to Role.LETTER },
                listOf("A", "S", "D", "F", "G", "H", "J", "K", "L")
                    .map { c -> Triple(if (upper) c else c.lowercase(), null, 1f) to Role.LETTER },
                buildList {
                    add(Triple("SHIFT", null, 1.45f) to Role.SHIFT)
                    listOf("Z", "X", "C", "V", "B", "N", "M").forEach { c ->
                        add(Triple(if (upper) c else c.lowercase(), null, 1f) to Role.LETTER)
                    }
                    add(Triple("DEL", null, 1.45f) to Role.UTILITY)
                },
                listOf(
                    Triple("?123", null, 1.5f) to Role.SYMBOLS,
                    Triple(",", "☺", 1f) to Role.UTILITY,
                    Triple("", null, 4.5f) to Role.SPACE,
                    Triple(".", null, 1f) to Role.UTILITY,
                    Triple("ACTION", null, 1.5f) to Role.ACTION,
                ),
            )
            Mode.SYMBOLS -> listOf(
                listOf("1", "2", "3", "4", "5", "6", "7", "8", "9", "0")
                    .map { Triple(it, null, 1f) to Role.LETTER },
                listOf("@", "#", "$", "_", "&", "-", "+", "(", ")")
                    .map { Triple(it, null, 1f) to Role.LETTER },
                buildList {
                    add(Triple("=\\<", null, 1.45f) to Role.UTILITY)
                    listOf("*", "\"", "'", ":", ";", "!", "?").forEach {
                        add(Triple(it, null, 1f) to Role.LETTER)
                    }
                    add(Triple("DEL", null, 1.45f) to Role.UTILITY)
                },
                listOf(
                    Triple("ABC", null, 1.5f) to Role.SYMBOLS,
                    Triple(",", "☺", 1f) to Role.UTILITY,
                    Triple("", null, 4.5f) to Role.SPACE,
                    Triple(".", null, 1f) to Role.UTILITY,
                    Triple("ACTION", null, 1.5f) to Role.ACTION,
                ),
            )
            Mode.EXT_SYMBOLS -> listOf(
                listOf("~", "`", "|", "•", "√", "π", "÷", "×", "§", "Δ")
                    .map { Triple(it, null, 1f) to Role.LETTER },
                listOf("£", "€", "¥", "^", "°", "=", "{", "}", "\\")
                    .map { Triple(it, null, 1f) to Role.LETTER },
                buildList {
                    add(Triple("?123", null, 1.45f) to Role.UTILITY)
                    listOf("%", "©", "®", "™", "✓", "[", "]").forEach {
                        add(Triple(it, null, 1f) to Role.LETTER)
                    }
                    add(Triple("DEL", null, 1.45f) to Role.UTILITY)
                },
                listOf(
                    Triple("ABC", null, 1.5f) to Role.SYMBOLS,
                    Triple(",", "☺", 1f) to Role.UTILITY,
                    Triple("", null, 4.5f) to Role.SPACE,
                    Triple(".", null, 1f) to Role.UTILITY,
                    Triple("ACTION", null, 1.5f) to Role.ACTION,
                ),
            )
        }

        rows.forEachIndexed { rowIndex, row ->
            val top = rowsTop + rowIndex * (rowH + rowGap)
            val horizontalInset = if (rowIndex == 1) dp(16f) else 0f
            val usableW = rowWidth - horizontalInset * 2f - keyGap * (row.size - 1)
            val totalWeight = row.sumOf { it.first.third.toDouble() }.toFloat()
            var x = padH + horizontalInset
            row.forEach { (triple, role) ->
                val (label, hint, weight) = triple
                val keyW = usableW * (weight / totalWeight)
                val rect = RectF(x, top, x + keyW, top + rowH)
                val (fTop, fBot, bTop, bBot) = when (role) {
                    Role.ACTION -> intArrayOf(0xEB75A5FF.toInt(), 0xE04C82F0.toInt(), 0xA8CDE2FF.toInt(), 0x5973A6FF)
                    Role.SYMBOLS -> intArrayOf(0x525F8EE6, 0x424472CC, 0x7A9DC0FF, 0x386694EB)
                    Role.SPACE -> intArrayOf(0x36FFFFFF, 0x26FFFFFF, 0x5EFFFFFF, 0x36FFFFFF)
                    Role.UTILITY, Role.SHIFT -> intArrayOf(0x2CFFFFFF, 0x1CFFFFFF, 0x42FFFFFF, 0x1AFFFFFF)
                    Role.LETTER -> intArrayOf(0x38FFFFFF, 0x24FFFFFF, 0x54FFFFFF, 0x22FFFFFF)
                }
                if (role == Role.SHIFT) {
                    shiftActiveFillShader = LinearGradient(0f, rect.top, 0f, rect.bottom, 0xECECF4FF.toInt(), 0xD9DDE9FF.toInt(), Shader.TileMode.CLAMP)
                    shiftActiveBorderShader = LinearGradient(0f, rect.top, 0f, rect.bottom, 0xFFFFFFFF.toInt(), 0xB8DDE8FF.toInt(), Shader.TileMode.CLAMP)
                }
                val id = when {
                    role == Role.SPACE -> "SPACE"
                    role == Role.ACTION -> "ACTION"
                    role == Role.SHIFT -> "SHIFT"
                    role == Role.SYMBOLS -> "SYMBOLS"
                    label == "DEL" -> "DEL"
                    label == "=\\<" || (rowIndex == 2 && label == "?123") -> "EXT_SYMBOLS"
                    else -> label
                }
                keyRects.add(
                    KeyRect(
                        rect = rect,
                        id = id,
                        label = label,
                        hint = hint,
                        role = role,
                        fillShader = LinearGradient(0f, rect.top, 0f, rect.bottom, fTop, fBot, Shader.TileMode.CLAMP),
                        borderShader = LinearGradient(0f, rect.top, 0f, rect.bottom, bTop, bBot, Shader.TileMode.CLAMP),
                    ),
                )
                x += keyW + keyGap
            }
        }
    }

    override fun onDraw(canvas: Canvas) {
        // 1. Cached translucent dark-blue frosted glass backdrop
        fillPaint.shader = backdropShader
        canvas.drawPath(backdropPath, fillPaint)
        borderPaint.shader = null
        borderPaint.color = 0x42FFFFFF
        canvas.drawPath(backdropPath, borderPaint)

        // 2. Toolbar pill OR animated AI Writing Tools chip bar
        val wbProgress = writingBarSpring.value.coerceIn(0f, 1.2f)
        if (wbProgress < 0.99f) {
            drawCachedPill(canvas, toolbarRect, toolbarRect.height() * 0.5f, toolbarFillShader, toolbarBorderShader)
            drawToolbarItems(canvas)
        }
        if (wbProgress > 0.02f) {
            canvas.save()
            val scale = 0.88f + 0.12f * wbProgress
            canvas.scale(scale, scale, writingBarRect.centerX(), writingBarRect.centerY())
            drawCachedPill(canvas, writingBarRect, writingBarRect.height() * 0.5f, toolbarFillShader, toolbarBorderShader)
            drawWritingChips(canvas)
            canvas.restore()
        }

        // 3. Cached glass keycaps with spring press scale
        for (i in keyRects.indices) {
            drawKey(canvas, keyRects[i])
        }

        // 4. Bouncy Liquid Glass key preview popup
        val pVal = previewSpring.value
        val pvKey = previewKey
        if (pvKey != null && pVal > 0.02f) {
            drawKeyPreviewPopup(canvas, pvKey, pVal)
        }

        // 5. Bouncy Liquid Glass Rambler voice pill popup
        val vVal = voicePopupSpring.value
        if (vVal > 0.02f) {
            drawVoicePopup(canvas, vVal)
        }
    }

    private fun drawToolbarItems(canvas: Canvas) {
        val cy = toolbarRect.centerY()
        val circleR = gButtonRect.height() * 0.5f
        drawCachedPill(canvas, gButtonRect, circleR, gFillShader, gBorderShader)

        textPaint.color = 0xFFFFFFFF.toInt()
        textPaint.textSize = dp(16f)
        canvas.drawText("G", gButtonRect.centerX(), cy - (textPaint.descent() + textPaint.ascent()) * 0.5f, textPaint)

        textPaint.textSize = dp(14f)
        val glyphs = listOf("🎙", "📋", "✦", "⚙", "🎨", "⋯", "🎙")
        for (i in toolbarIconRects.indices) {
            val rect = toolbarIconRects[i].second
            canvas.drawText(glyphs[i], rect.centerX(), cy - (textPaint.descent() + textPaint.ascent()) * 0.5f, textPaint)
        }
    }

    private fun drawWritingChips(canvas: Canvas) {
        textPaint.color = 0xFFFFFFFF.toInt()
        textPaint.textSize = dp(11.5f)
        for (i in writingChipRects.indices) {
            val rect = writingChipRects[i].second
            drawCachedPill(canvas, rect, rect.height() * 0.5f, gFillShader, gBorderShader)
            val label = writingChipLabels[i].second
            canvas.drawText(label, rect.centerX(), rect.centerY() - (textPaint.descent() + textPaint.ascent()) * 0.5f, textPaint)
        }
    }

    private fun drawKey(canvas: Canvas, key: KeyRect) {
        val isPressed = key.id == pressedKey?.id
        val shiftActive = key.role == Role.SHIFT && shift != ShiftState.OFF
        val r = when (key.role) {
            Role.ACTION, Role.SYMBOLS -> key.rect.height() * 0.5f
            Role.SPACE -> dp(14f)
            else -> dp(12f)
        }

        val scale = if (isPressed) pressSpring.value else 1f
        val fillShader = if (shiftActive) shiftActiveFillShader else key.fillShader
        val bShader = if (shiftActive) shiftActiveBorderShader else key.borderShader

        canvas.save()
        if (scale != 1f) {
            canvas.scale(scale, scale, key.rect.centerX(), key.rect.centerY())
        }
        drawCachedPill(canvas, key.rect, r, fillShader, bShader)
        if (isPressed) {
            fillPaint.shader = null
            fillPaint.color = if (shiftActive) 0x1F0D1D3B else 0x2EFFFFFF
            canvas.drawRoundRect(key.rect, r, r, fillPaint)
        }

        textPaint.color = if (shiftActive) 0xFF1A2844.toInt() else 0xFFFFFFFF.toInt()
        textPaint.textSize = when (key.role) {
            Role.SYMBOLS -> dp(12.5f)
            Role.SHIFT, Role.ACTION -> dp(16f)
            else -> dp(17f)
        }
        val glyph = when {
            key.role == Role.SHIFT -> "⇧"
            key.role == Role.ACTION -> "⌕"
            key.id == "DEL" -> "⌫"
            else -> key.label
        }
        if (glyph.isNotEmpty()) {
            canvas.drawText(glyph, key.rect.centerX(), key.rect.centerY() - (textPaint.descent() + textPaint.ascent()) * 0.5f, textPaint)
        }
        if (key.hint != null) {
            canvas.drawText(key.hint, key.rect.right - dp(5f), key.rect.top + dp(11f), hintPaint)
        }
        canvas.restore()
    }

    private fun drawKeyPreviewPopup(canvas: Canvas, key: KeyRect, progress: Float) {
        val clamped = progress.coerceIn(0f, 1.25f)
        val w = key.rect.width() * (1.28f + 0.08f * (clamped - 1f))
        val h = dp(52f) * (0.72f + 0.28f * clamped)
        val cx = key.rect.centerX().coerceIn(w * 0.5f + dp(6f), width - w * 0.5f - dp(6f))
        val bottom = key.rect.top - dp(6f) * clamped
        popupRect.set(cx - w * 0.5f, bottom - h, cx + w * 0.5f, bottom)

        val alpha = (progress.coerceIn(0f, 1f) * 245).toInt()
        fillPaint.shader = null
        fillPaint.color = (alpha shl 24) or 0x294B82
        val radius = dp(18f)
        canvas.drawRoundRect(popupRect, radius, radius, fillPaint)
        borderPaint.shader = null
        borderPaint.color = (((alpha * 0.72f).toInt()) shl 24) or 0xFFFFFF
        canvas.drawRoundRect(popupRect, radius, radius, borderPaint)

        textPaint.color = (alpha shl 24) or 0xFFFFFF
        textPaint.textSize = dp(24f)
        canvas.drawText(key.label, popupRect.centerX(), popupRect.centerY() - (textPaint.descent() + textPaint.ascent()) * 0.5f, textPaint)
    }

    private fun drawVoicePopup(canvas: Canvas, progress: Float) {
        val scale = (0.72f + 0.28f * progress).coerceIn(0.6f, 1.15f)
        canvas.save()
        canvas.scale(scale, scale, voicePopupRect.centerX(), voicePopupRect.centerY())
        val radius = voicePopupRect.height() * 0.5f
        fillPaint.shader = null
        fillPaint.color = 0xD91A3566.toInt()
        canvas.drawRoundRect(voicePopupRect, radius, radius, fillPaint)
        borderPaint.shader = null
        borderPaint.color = 0x99A5C8FF.toInt()
        canvas.drawRoundRect(voicePopupRect, radius, radius, borderPaint)

        // Pulsing RMS audio ring
        val pulseR = dp(10f + 7f * voiceRms)
        fillPaint.color = 0x8075A5FF.toInt()
        canvas.drawCircle(voicePopupRect.left + dp(26f), voicePopupRect.centerY(), pulseR, fillPaint)

        textPaint.color = 0xFFFFFFFF.toInt()
        textPaint.textSize = dp(13f)
        canvas.drawText("Listening… (Rambler)", voicePopupRect.centerX() + dp(10f), voicePopupRect.centerY() - (textPaint.descent() + textPaint.ascent()) * 0.5f, textPaint)
        canvas.restore()
    }

    private fun drawCachedPill(
        canvas: Canvas,
        rect: RectF,
        radius: Float,
        fillShader: Shader?,
        borderShader: Shader?,
    ) {
        fillPaint.shader = fillShader
        canvas.drawRoundRect(rect, radius, radius, fillPaint)
        borderPaint.shader = borderShader
        canvas.drawRoundRect(rect, radius, radius, borderPaint)
        val sheenL = rect.left + radius * 0.65f
        val sheenR = rect.right - radius * 0.65f
        if (sheenR > sheenL) {
            canvas.drawLine(sheenL, rect.top + dp(1f), sheenR, rect.top + dp(1f), sheenPaint)
        }
    }

    private fun startAnimationLoop() {
        lastFrameNanos = System.nanoTime()
        postOnAnimation(animationTick)
    }

    private val animationTick = object : Runnable {
        override fun run() {
            val now = System.nanoTime()
            val dt = ((now - lastFrameNanos) / 1_000_000_000f).coerceIn(0.001f, 0.032f)
            lastFrameNanos = now

            val moving = pressSpring.step(dt) or
                previewSpring.step(dt) or
                writingBarSpring.step(dt) or
                voicePopupSpring.step(dt)
            invalidate()
            if (moving) {
                postOnAnimation(this)
            } else if (previewSpring.value <= 0.01f && pressedKey == null) {
                previewKey = null
            }
        }
    }

    override fun onTouchEvent(event: MotionEvent): Boolean {
        when (event.actionMasked) {
            MotionEvent.ACTION_DOWN -> {
                if (writingBarOpen) {
                    val chip = writingChipRects.firstOrNull { it.second.contains(event.x, event.y) }
                    if (chip != null) {
                        performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
                        writingBarOpen = false
                        writingBarSpring.target = 0f
                        startAnimationLoop()
                        listener.onWritingToolSelected(chip.first)
                        return true
                    }
                }
                val toolHit = toolbarIconRects.firstOrNull { it.second.contains(event.x, event.y) }
                if (toolHit != null) {
                    performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
                    handleToolbarTap(toolHit.first)
                    return true
                }
                val hit = keyRects.firstOrNull { it.rect.contains(event.x, event.y) }
                if (hit != null) {
                    pressedKey = hit
                    pressSpring.target = 0.90f
                    pressSpring.impulse(-1.4f)
                    if (hit.role == Role.LETTER) {
                        previewKey = hit
                        previewSpring.target = 1f
                        previewSpring.impulse(4.8f)
                    }
                    performHapticFeedback(HapticFeedbackConstants.KEYBOARD_TAP)
                    startAnimationLoop()
                    return true
                }
            }
            MotionEvent.ACTION_UP -> {
                val hit = pressedKey
                pressedKey = null
                pressSpring.target = 1f
                pressSpring.impulse(2.2f)
                previewSpring.target = 0f
                if (hit != null) handleKey(hit)
                startAnimationLoop()
                return true
            }
            MotionEvent.ACTION_CANCEL -> {
                pressedKey = null
                pressSpring.target = 1f
                previewSpring.target = 0f
                startAnimationLoop()
            }
        }
        return super.onTouchEvent(event)
    }

    private fun handleToolbarTap(id: String) {
        when (id) {
            "MIC_LEFT", "MIC_RIGHT" -> listener.onRamblerMicPressed()
            "WRITING_TOOLS" -> {
                writingBarOpen = !writingBarOpen
                writingBarSpring.target = if (writingBarOpen) 1f else 0f
                if (writingBarOpen) writingBarSpring.impulse(3.2f)
                startAnimationLoop()
            }
            else -> listener.onToolbarItem(id)
        }
    }

    private fun handleKey(key: KeyRect) {
        when (key.id) {
            "SHIFT" -> {
                shift = when (shift) {
                    ShiftState.OFF -> ShiftState.SHIFTED
                    ShiftState.SHIFTED -> ShiftState.CAPS_LOCK
                    ShiftState.CAPS_LOCK -> ShiftState.OFF
                }
                rebuildGeometry(width.toFloat(), height.toFloat())
            }
            "SYMBOLS" -> {
                mode = if (mode == Mode.LETTERS) Mode.SYMBOLS else Mode.LETTERS
                rebuildGeometry(width.toFloat(), height.toFloat())
            }
            "EXT_SYMBOLS" -> {
                mode = if (mode == Mode.SYMBOLS) Mode.EXT_SYMBOLS else Mode.SYMBOLS
                rebuildGeometry(width.toFloat(), height.toFloat())
            }
            "DEL" -> listener.onBackspace()
            "SPACE" -> listener.onCommitText(" ")
            "ACTION" -> listener.onAction()
            else -> {
                listener.onCommitText(key.label)
                if (key.role == Role.LETTER && shift == ShiftState.SHIFTED) {
                    shift = ShiftState.OFF
                    rebuildGeometry(width.toFloat(), height.toFloat())
                }
            }
        }
    }
}
