//! Glassmorphism UI design tokens exported as the single source of truth
//! for the Android IME renderer.

/// ARGB color pair for vertical linear gradients.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GradientColors {
    pub top: u32,
    pub bottom: u32,
}

/// Complete surface styling for a single glassmorphism key or toolbar surface.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SurfaceStyle {
    pub fill: GradientColors,
    pub border: GradientColors,
    pub foreground: u32,
    pub secondary_foreground: u32,
    pub pressed_overlay: u32,
    pub ripple: u32,
    pub corner_radius_dp: u16,
}

/// Complete dark-blue frosted glassmorphism theme matching the reference design.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlassTheme {
    pub backdrop: GradientColors,
    pub backdrop_rim: u32,
    pub backdrop_top_corner_dp: u16,
    pub backdrop_blur_radius_dp: u16,

    pub toolbar_pill_fill: GradientColors,
    pub toolbar_pill_border: GradientColors,
    pub toolbar_highlight: u32,
    pub toolbar_divider: u32,

    pub toolbar_circle: SurfaceStyle,
    pub letter: SurfaceStyle,
    pub utility: SurfaceStyle,
    pub space: SurfaceStyle,
    pub symbols: SurfaceStyle,
    pub shift_active: SurfaceStyle,
    pub action: SurfaceStyle,
}

impl Default for GlassTheme {
    fn default() -> Self {
        Self::dark_blue_glass()
    }
}

impl GlassTheme {
    /// Frosted dark-blue glassmorphism palette modeled directly after the
    /// uploaded keyboard concept.
    pub const fn dark_blue_glass() -> Self {
        Self {
            backdrop: GradientColors {
                top: 0x5915294D,
                bottom: 0x8F0B1933,
            },
            backdrop_rim: 0x42FFFFFF,
            backdrop_top_corner_dp: 24,
            backdrop_blur_radius_dp: 22,

            toolbar_pill_fill: GradientColors {
                top: 0x2EFFFFFF,
                bottom: 0x1AFFFFFF,
            },
            toolbar_pill_border: GradientColors {
                top: 0x52FFFFFF,
                bottom: 0x24FFFFFF,
            },
            toolbar_highlight: 0x40FFFFFF,
            toolbar_divider: 0x38FFFFFF,

            toolbar_circle: SurfaceStyle {
                fill: GradientColors {
                    top: 0x42FFFFFF,
                    bottom: 0x29FFFFFF,
                },
                border: GradientColors {
                    top: 0x66FFFFFF,
                    bottom: 0x2BFFFFFF,
                },
                foreground: 0xFFFFFFFF,
                secondary_foreground: 0xC4FFFFFF,
                pressed_overlay: 0x2EFFFFFF,
                ripple: 0x40FFFFFF,
                corner_radius_dp: 999,
            },
            letter: SurfaceStyle {
                fill: GradientColors {
                    top: 0x38FFFFFF,
                    bottom: 0x24FFFFFF,
                },
                border: GradientColors {
                    top: 0x54FFFFFF,
                    bottom: 0x22FFFFFF,
                },
                foreground: 0xFFFFFFFF,
                secondary_foreground: 0xC4FFFFFF,
                pressed_overlay: 0x2EFFFFFF,
                ripple: 0x40FFFFFF,
                corner_radius_dp: 12,
            },
            utility: SurfaceStyle {
                fill: GradientColors {
                    top: 0x2CFFFFFF,
                    bottom: 0x1CFFFFFF,
                },
                border: GradientColors {
                    top: 0x42FFFFFF,
                    bottom: 0x1AFFFFFF,
                },
                foreground: 0xFFFFFFFF,
                secondary_foreground: 0xC4FFFFFF,
                pressed_overlay: 0x2EFFFFFF,
                ripple: 0x40FFFFFF,
                corner_radius_dp: 12,
            },
            space: SurfaceStyle {
                fill: GradientColors {
                    top: 0x36FFFFFF,
                    bottom: 0x26FFFFFF,
                },
                border: GradientColors {
                    top: 0x5EFFFFFF,
                    bottom: 0x36FFFFFF,
                },
                foreground: 0xFFFFFFFF,
                secondary_foreground: 0xC4FFFFFF,
                pressed_overlay: 0x2EFFFFFF,
                ripple: 0x40FFFFFF,
                corner_radius_dp: 14,
            },
            symbols: SurfaceStyle {
                fill: GradientColors {
                    top: 0x525F8EE6,
                    bottom: 0x424472CC,
                },
                border: GradientColors {
                    top: 0x7A9DC0FF,
                    bottom: 0x386694EB,
                },
                foreground: 0xFFFFFFFF,
                secondary_foreground: 0xC4FFFFFF,
                pressed_overlay: 0x2EFFFFFF,
                ripple: 0x4DFFFFFF,
                corner_radius_dp: 999,
            },
            shift_active: SurfaceStyle {
                fill: GradientColors {
                    top: 0xECECF4FF,
                    bottom: 0xD9DDE9FF,
                },
                border: GradientColors {
                    top: 0xFFFFFFFF,
                    bottom: 0xB8DDE8FF,
                },
                foreground: 0xFF1A2844,
                secondary_foreground: 0xFF1A2844,
                pressed_overlay: 0x1F0D1D3B,
                ripple: 0x261A2844,
                corner_radius_dp: 12,
            },
            action: SurfaceStyle {
                fill: GradientColors {
                    top: 0xEB75A5FF,
                    bottom: 0xE04C82F0,
                },
                border: GradientColors {
                    top: 0xA8CDE2FF,
                    bottom: 0x5973A6FF,
                },
                foreground: 0xFFFFFFFF,
                secondary_foreground: 0xC4FFFFFF,
                pressed_overlay: 0x2EFFFFFF,
                ripple: 0x4DFFFFFF,
                corner_radius_dp: 999,
            },
        }
    }

    /// Serializes the theme tokens to compact JSON for Android/Kotlin consumption
    /// without requiring external serde dependencies.
    pub fn to_json(&self) -> String {
        format!(
            "{{\"backdropTop\":{},\"backdropBottom\":{},\"backdropRim\":{},\"backdropTopCornerDp\":{},\"backdropBlurRadiusDp\":{},\"toolbarFillTop\":{},\"toolbarFillBottom\":{},\"toolbarBorderTop\":{},\"toolbarBorderBottom\":{},\"toolbarHighlight\":{},\"toolbarDivider\":{},\"keyCornerDp\":{},\"spaceCornerDp\":{},\"actionFillTop\":{},\"actionFillBottom\":{},\"shiftActiveFillTop\":{},\"shiftActiveIcon\":{}}}",
            self.backdrop.top,
            self.backdrop.bottom,
            self.backdrop_rim,
            self.backdrop_top_corner_dp,
            self.backdrop_blur_radius_dp,
            self.toolbar_pill_fill.top,
            self.toolbar_pill_fill.bottom,
            self.toolbar_pill_border.top,
            self.toolbar_pill_border.bottom,
            self.toolbar_highlight,
            self.toolbar_divider,
            self.letter.corner_radius_dp,
            self.space.corner_radius_dp,
            self.action.fill.top,
            self.action.fill.bottom,
            self.shift_active.fill.top,
            self.shift_active.foreground,
        )
    }
}
