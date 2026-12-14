use iced::theme::{self, Mode, Palette, Style};
use iced::{Color, color};
use std::sync::LazyLock;

/*
In-memory caching.
This fixes the perf bug
caused by Iced repeatedly calling `palette`.

Coincidentally, this also ensures consistent colors across the GUI,
at the cost of requiring a restart to update the palette.
(this is just a patch, not a fix)
*/
pub static OS_COLOR_SCHEME: LazyLock<dark_light::Mode> =
    LazyLock::new(|| dark_light::detect().unwrap_or(dark_light::Mode::Unspecified));

#[derive(Default, Debug, PartialEq, Eq, Copy, Clone)]
/// Color scheme
pub enum Theme {
    #[default]
    /// `Dark` or `Light`, according to `dark_light`
    Auto,
    /// `Dark`-ish and purple
    Lupin,
    /// white on black
    Dark,
    /// black on white
    Light,
}

#[derive(Debug, Clone, Copy)]
pub struct BaseColors {
    /// Window background
    pub background: Color,
    /// Cards, panels, header bar
    pub foreground: Color,
    /// Inputs, menus and neutral buttons (sits on top of `foreground`)
    pub elevated: Color,
    /// Hairline borders and separators
    pub border: Color,
}

#[derive(Debug, Clone, Copy)]
pub struct NormalColors {
    /// Fill of primary buttons: the accent, deepened so white text passes WCAG AA
    pub primary: Color,
    #[allow(dead_code, reason = "Reserved for future palette updates")]
    pub secondary: Color,
    /// Secondary/muted text
    pub surface: Color,
    /// Muted danger
    pub error: Color,
}

#[derive(Debug, Clone, Copy)]
pub struct BrightColors {
    /// Accent: primary actions, focus rings, selection
    pub primary: Color,
    /// Success: restore/enable
    pub secondary: Color,
    /// Main text
    pub surface: Color,
    /// Danger: uninstall/disable, errors
    pub error: Color,
}

#[derive(Debug, Clone, Copy)]
pub struct ColorPalette {
    pub base: BaseColors,
    pub normal: NormalColors,
    pub bright: BrightColors,
}

impl Theme {
    pub const ALL: [Self; 4] = [Self::Auto, Self::Lupin, Self::Dark, Self::Light];

    #[allow(
        clippy::unreadable_literal,
        reason = "https://github.com/Universal-Debloater-Alliance/universal-android-debloater-next-generation/pull/578#discussion_r1759653408"
    )]
    /// This `fn` _could_ be `const`,
    /// but `deref`ing a lazy-`static` is non-`const`.
    #[must_use]
    pub fn palette(self) -> ColorPalette {
        // Deep slate with an indigo-violet accent.
        const DARK: ColorPalette = ColorPalette {
            base: BaseColors {
                background: color!(0x0E1016),
                foreground: color!(0x161922),
                elevated: color!(0x1F2330),
                border: color!(0x2A2F3E),
            },
            normal: NormalColors {
                primary: color!(0x6C5CE7),
                secondary: color!(0x1F6F55),
                surface: color!(0x8A90A2),
                error: color!(0x7F1D35),
            },
            bright: BrightColors {
                primary: color!(0x8B7CFF),
                secondary: color!(0x34D399),
                surface: color!(0xE7E9F0),
                error: color!(0xFB6185),
            },
        };
        // White cards on a cool-grey canvas.
        const LIGHT: ColorPalette = ColorPalette {
            base: BaseColors {
                background: color!(0xF3F4F8),
                foreground: color!(0xFFFFFF),
                elevated: color!(0xF5F6FA),
                border: color!(0xDCE0EA),
            },
            normal: NormalColors {
                primary: color!(0x5B47E0),
                secondary: color!(0xA7F3D0),
                surface: color!(0x646B7E),
                error: color!(0xFECDD3),
            },
            bright: BrightColors {
                primary: color!(0x5B47E0),
                secondary: color!(0x059669),
                surface: color!(0x161A23),
                error: color!(0xE11D48),
            },
        };
        // Dracula-inspired purple.
        const LUPIN: ColorPalette = ColorPalette {
            base: BaseColors {
                background: color!(0x1E1F29),
                foreground: color!(0x282A36),
                elevated: color!(0x323443),
                border: color!(0x44475A),
            },
            normal: NormalColors {
                primary: color!(0x7C5CCF),
                secondary: color!(0x2F6B4F),
                surface: color!(0x9EA2B8),
                error: color!(0x8A2A3E),
            },
            bright: BrightColors {
                primary: color!(0xBD93F9),
                secondary: color!(0x50FA7B),
                surface: color!(0xF8F8F2),
                error: color!(0xFF5577),
            },
        };
        match self {
            Self::Dark => DARK,
            Self::Light => LIGHT,
            Self::Lupin => LUPIN,
            Self::Auto => match *OS_COLOR_SCHEME {
                dark_light::Mode::Light => LIGHT,
                dark_light::Mode::Dark | dark_light::Mode::Unspecified => DARK,
            },
        }
    }
}

impl std::fmt::Display for Theme {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "{}",
            match self {
                Self::Dark => "Dark",
                Self::Light => "Light",
                Self::Lupin => "Lupin",
                Self::Auto => "Auto (follow system theme)",
            }
        )
    }
}

/// Converts a string to the GUI's Theme type
#[must_use]
pub fn string_to_theme(theme: &str) -> Theme {
    match theme {
        "Lupin" => Theme::Lupin,
        "Dark" => Theme::Dark,
        "Light" => Theme::Light,
        _ => Theme::Auto,
    }
}

impl theme::Base for Theme {
    fn default(preference: Mode) -> Self {
        match preference {
            Mode::Light => Self::Light,
            Mode::Dark => Self::Dark,
            Mode::None => match *OS_COLOR_SCHEME {
                dark_light::Mode::Light => Self::Light,
                dark_light::Mode::Dark | dark_light::Mode::Unspecified => Self::Dark,
            },
        }
    }

    fn mode(&self) -> Mode {
        let resolved = match self {
            Self::Auto => match *OS_COLOR_SCHEME {
                dark_light::Mode::Light => Self::Light,
                dark_light::Mode::Dark | dark_light::Mode::Unspecified => Self::Dark,
            },
            other => *other,
        };

        match resolved {
            Self::Light => Mode::Light,
            _ => Mode::Dark,
        }
    }

    fn base(&self) -> Style {
        let p = Self::palette(*self);
        Style {
            background_color: p.base.background,
            text_color: p.bright.surface,
        }
    }

    fn palette(&self) -> Option<Palette> {
        let p = Self::palette(*self);
        Some(Palette {
            background: p.base.background,
            text: p.bright.surface,
            primary: p.bright.primary,
            success: p.bright.secondary,
            warning: p.normal.surface,
            danger: p.normal.error,
        })
    }

    fn name(&self) -> &str {
        match self {
            Self::Dark => "Dark",
            Self::Light => "Light",
            Self::Lupin => "Lupin",
            Self::Auto => "Auto",
        }
    }
}
