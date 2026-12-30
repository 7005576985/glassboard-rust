package com.glassboard.ime

import kotlin.math.abs

/**
 * Allocation-free damped spring simulator tuned for 120 Hz displays
 * (e.g. MediaTek Dimensity 7025 Ultra phones) with playful iOS Liquid Glass
 * bounce and overshoot.
 */
class LiquidGlassSpring(
    var value: Float = 0f,
    private val stiffness: Float = 520f,
    private val damping: Float = 24f,
) {
    var target: Float = value
    private var velocity: Float = 0f

    fun snapTo(v: Float) {
        value = v
        target = v
        velocity = 0f
    }

    fun impulse(v: Float) {
        velocity += v
    }

    /** Advances the spring by `dtSec` (clamped for frame drops). Returns true while still moving. */
    fun step(dtSec: Float): Boolean {
        val dt = dtSec.coerceIn(0.001f, 0.032f)
        val force = (target - value) * stiffness
        val damper = velocity * damping
        val accel = force - damper
        velocity += accel * dt
        value += velocity * dt

        val settled = abs(target - value) < 0.002f && abs(velocity) < 0.01f
        if (settled) {
            value = target
            velocity = 0f
            return false
        }
        return true
    }
}
