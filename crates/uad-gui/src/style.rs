#![allow(
    non_snake_case,
    clippy::trivially_copy_pass_by_ref,
    clippy::wildcard_imports,
    reason = "Iced style modules use PascalCase and &Theme; wildcard for local convenience"
)]
//! Visual design of the GUI.
//!
//! Design tokens (see [`crate::theme::ColorPalette`]):
//! - `base.background` window, `base.foreground` cards/header,
//!   `base.elevated` inputs/menus/neutral buttons, `base.border` hairlines
//! - `bright.primary` accent, `bright.secondary` success,
//!   `bright.error` danger, `bright.surface` text, `normal.surface` muted text
//!
//! Shape: 8px radius for controls, 10px for cards, 1px hairline borders.

use crate::theme::{ColorPalette, Theme};
use iced::widget::{
    button, checkbox, container, overlay, pick_list, qr_code, radio, scrollable, text, text_editor,
    text_input,
};
use iced::{Background, Border, Color, Shadow, Vector};

/// Corner radius of buttons, inputs and menus
pub const RADIUS: f32 = 8.0;
/// Corner radius of cards and panels
pub const CARD_RADIUS: f32 = 10.0;

/// Linear blend from `a` to `b` (`t` = 0 → `a`, `t` = 1 → `b`)
fn mix(a: Color, b: Color, t: f32) -> Color {
    Color {
        r: a.r + (b.r - a.r) * t,
        g: a.g + (b.g - a.g) * t,
        b: a.b + (b.b - a.b) * t,
        a: a.a + (b.a - a.a) * t,
    }
}

fn border(color: Color, width: f32, radius: f32) -> Border {
    Border {
        color,
        width,
        radius: radius.into(),
    }
}

fn soft_shadow(p: &ColorPalette, strength: f32) -> Shadow {
    // Shadows are barely visible on dark backgrounds; that's intended.
    let _ = p;
    Shadow {
        color: Color::from_rgba(0.0, 0.0, 0.0, strength),
        offset: Vector::new(0.0, 2.0),
        blur_radius: 8.0,
    }
}

// Implement theming catalogs for our custom `Theme` so generic widgets
// like `Button<'_, Message, Theme, Renderer>` compile.

impl button::Catalog for Theme {
    type Class<'a> = button::StyleFn<'a, Theme>;

    fn default<'a>() -> <Self as button::Catalog>::Class<'a> {
        Box::new(|t: &Theme, s: button::Status| Button::Secondary(t, s))
    }

    fn style(
        &self,
        class: &<Self as button::Catalog>::Class<'_>,
        status: button::Status,
    ) -> button::Style {
        (class)(self, status)
    }
}

impl checkbox::Catalog for Theme {
    type Class<'a> = checkbox::StyleFn<'a, Theme>;

    fn default<'a>() -> <Self as checkbox::Catalog>::Class<'a> {
        Box::new(|t: &Theme, s: checkbox::Status| CheckBox::SettingsEnabled(t, s))
    }

    fn style(
        &self,
        class: &<Self as checkbox::Catalog>::Class<'_>,
        status: checkbox::Status,
    ) -> checkbox::Style {
        (class)(self, status)
    }
}

impl container::Catalog for Theme {
    type Class<'a> = container::StyleFn<'a, Theme>;

    fn default<'a>() -> <Self as container::Catalog>::Class<'a> {
        Box::new(|t: &Theme| Container::Background(t))
    }

    fn style(&self, class: &<Self as container::Catalog>::Class<'_>) -> container::Style {
        (class)(self)
    }
}

impl scrollable::Catalog for Theme {
    type Class<'a> = scrollable::StyleFn<'a, Theme>;

    fn default<'a>() -> <Self as scrollable::Catalog>::Class<'a> {
        Box::new(|t: &Theme, s: scrollable::Status| Scrollable::Description(t, s))
    }

    fn style(
        &self,
        class: &<Self as scrollable::Catalog>::Class<'_>,
        status: scrollable::Status,
    ) -> scrollable::Style {
        (class)(self, status)
    }
}

impl text::Catalog for Theme {
    type Class<'a> = text::StyleFn<'a, Theme>;

    fn default<'a>() -> <Self as text::Catalog>::Class<'a> {
        Box::new(|t: &Theme| Text::Default(t))
    }

    fn style(&self, class: &<Self as text::Catalog>::Class<'_>) -> text::Style {
        (class)(self)
    }
}

impl qr_code::Catalog for Theme {
    type Class<'a> = qr_code::StyleFn<'a, Theme>;

    // Always black-on-white, whatever the theme: dark-mode QR codes scan poorly.
    fn default<'a>() -> <Self as qr_code::Catalog>::Class<'a> {
        Box::new(|_: &Theme| qr_code::Style {
            cell: Color::BLACK,
            background: Color::WHITE,
        })
    }

    fn style(&self, class: &<Self as qr_code::Catalog>::Class<'_>) -> qr_code::Style {
        (class)(self)
    }
}

impl text_input::Catalog for Theme {
    type Class<'a> = text_input::StyleFn<'a, Theme>;

    fn default<'a>() -> <Self as text_input::Catalog>::Class<'a> {
        Box::new(|t: &Theme, s: text_input::Status| {
            let p = t.palette();
            let border_color = match s {
                text_input::Status::Focused { .. } => p.bright.primary,
                text_input::Status::Hovered => mix(p.base.border, p.bright.primary, 0.45),
                text_input::Status::Active | text_input::Status::Disabled => p.base.border,
            };
            text_input::Style {
                background: Background::Color(if matches!(s, text_input::Status::Disabled) {
                    p.base.foreground
                } else {
                    p.base.elevated
                }),
                border: border(border_color, 1.0, RADIUS),
                icon: p.normal.surface,
                placeholder: p.normal.surface,
                value: p.bright.surface,
                selection: p.bright.primary.scale_alpha(0.35),
            }
        })
    }

    fn style(
        &self,
        class: &<Self as text_input::Catalog>::Class<'_>,
        status: text_input::Status,
    ) -> text_input::Style {
        (class)(self, status)
    }
}

impl pick_list::Catalog for Theme {
    type Class<'a> = pick_list::StyleFn<'a, Theme>;

    fn default<'a>() -> <Self as pick_list::Catalog>::Class<'a> {
        Box::new(|t: &Theme, s: pick_list::Status| {
            let p = t.palette();
            let (border_color, handle) = match s {
                pick_list::Status::Opened { .. } => (p.bright.primary, p.bright.primary),
                pick_list::Status::Hovered => {
                    (mix(p.base.border, p.bright.primary, 0.45), p.bright.surface)
                }
                pick_list::Status::Active => (p.base.border, p.normal.surface),
            };
            pick_list::Style {
                text_color: p.bright.surface,
                placeholder_color: p.normal.surface,
                handle_color: handle,
                background: Background::Color(p.base.elevated),
                border: border(border_color, 1.0, RADIUS),
            }
        })
    }

    fn style(
        &self,
        class: &<Self as pick_list::Catalog>::Class<'_>,
        status: pick_list::Status,
    ) -> pick_list::Style {
        (class)(self, status)
    }
}

impl overlay::menu::Catalog for Theme {
    type Class<'a> = overlay::menu::StyleFn<'a, Theme>;

    fn default<'a>() -> <Self as overlay::menu::Catalog>::Class<'a> {
        Box::new(|t: &Theme| {
            let p = t.palette();
            overlay::menu::Style {
                text_color: p.bright.surface,
                background: p.base.elevated.into(),
                border: border(p.base.border, 1.0, RADIUS),
                selected_text_color: p.bright.surface,
                selected_background: p.bright.primary.scale_alpha(0.28).into(),
                shadow: soft_shadow(&p, 0.25),
            }
        })
    }

    fn style(&self, class: &<Self as overlay::menu::Catalog>::Class<'_>) -> overlay::menu::Style {
        (class)(self)
    }
}

impl radio::Catalog for Theme {
    type Class<'a> = radio::StyleFn<'a, Theme>;

    fn default<'a>() -> <Self as radio::Catalog>::Class<'a> {
        Box::new(|t: &Theme, s: radio::Status| {
            let p = t.palette();
            let (selected, hovered) = match s {
                radio::Status::Active { is_selected } => (is_selected, false),
                radio::Status::Hovered { is_selected } => (is_selected, true),
            };
            radio::Style {
                background: p.base.elevated.into(),
                dot_color: p.bright.primary,
                border_width: if selected { 2.0 } else { 1.0 },
                border_color: if selected || hovered {
                    p.bright.primary
                } else {
                    p.base.border
                },
                text_color: None,
            }
        })
    }

    fn style(
        &self,
        class: &<Self as radio::Catalog>::Class<'_>,
        status: radio::Status,
    ) -> radio::Style {
        (class)(self, status)
    }
}

impl text_editor::Catalog for Theme {
    type Class<'a> = text_editor::StyleFn<'a, Theme>;

    fn default<'a>() -> <Self as text_editor::Catalog>::Class<'a> {
        Box::new(|t: &Theme, _s: text_editor::Status| {
            let p = t.palette();
            text_editor::Style {
                background: Background::Color(p.base.foreground),
                border: border(Color::TRANSPARENT, 0.0, 0.0),
                placeholder: p.normal.surface,
                value: p.bright.surface,
                selection: p.bright.primary.scale_alpha(0.35),
            }
        })
    }

    fn style(
        &self,
        class: &<Self as text_editor::Catalog>::Class<'_>,
        status: text_editor::Status,
    ) -> text_editor::Style {
        (class)(self, status)
    }
}

// Rule styling for custom Theme (needed by vertical_rule)
impl iced::widget::rule::Catalog for Theme {
    type Class<'a> = iced::widget::rule::StyleFn<'a, Theme>;

    fn default<'a>() -> <Self as iced::widget::rule::Catalog>::Class<'a> {
        Box::new(|t: &Theme| {
            let p = t.palette();
            iced::widget::rule::Style {
                color: p.base.border,
                radius: 1.0.into(),
                fill_mode: iced::widget::rule::FillMode::Full,
                snap: true,
            }
        })
    }

    fn style(
        &self,
        class: &<Self as iced::widget::rule::Catalog>::Class<'_>,
    ) -> iced::widget::rule::Style {
        (class)(self)
    }
}

pub mod Container {
    use super::*;

    #[allow(dead_code, reason = "Used by other themes or future styles")]
    #[must_use]
    pub fn Invisible(_: &Theme) -> container::Style {
        container::Style::default()
    }

    /// Card: raised panel with a hairline border
    #[must_use]
    pub fn Frame(theme: &Theme) -> container::Style {
        let p = theme.palette();
        container::Style {
            background: Some(Background::Color(p.base.foreground)),
            text_color: Some(p.bright.surface),
            border: border(p.base.border, 1.0, CARD_RADIUS),
            shadow: soft_shadow(&p, 0.06),
            snap: true,
        }
    }

    /// Top navigation bar
    #[must_use]
    pub fn Header(theme: &Theme) -> container::Style {
        let p = theme.palette();
        container::Style {
            background: Some(Background::Color(p.base.foreground)),
            text_color: Some(p.bright.surface),
            border: border(p.base.border, 1.0, 0.0),
            shadow: soft_shadow(&p, 0.12),
            snap: true,
        }
    }

    /// Warning/notice card, tinted with the danger color
    #[must_use]
    pub fn BorderedFrame(theme: &Theme) -> container::Style {
        let p = theme.palette();
        container::Style {
            background: Some(Background::Color(mix(
                p.base.foreground,
                p.bright.error,
                0.07,
            ))),
            text_color: Some(p.bright.surface),
            border: border(p.bright.error.scale_alpha(0.45), 1.0, CARD_RADIUS),
            shadow: Shadow::default(),
            snap: true,
        }
    }

    #[allow(dead_code, reason = "Currently unused in some views")]
    #[must_use]
    pub fn Tooltip(theme: &Theme) -> container::Style {
        let p = theme.palette();
        container::Style {
            background: Some(Background::Color(p.base.elevated)),
            text_color: Some(p.bright.surface),
            border: border(p.base.border, 1.0, 6.0),
            shadow: soft_shadow(&p, 0.3),
            snap: true,
        }
    }

    #[must_use]
    pub fn Background(theme: &Theme) -> container::Style {
        let p = theme.palette();
        container::Style {
            background: Some(Background::Color(p.base.background)),
            text_color: Some(p.bright.surface),
            border: border(Color::TRANSPARENT, 0.0, 0.0),
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

pub mod Button {
    use super::*;

    fn style(bg: Color, text_color: Color, border_color: Color) -> button::Style {
        button::Style {
            background: Some(Background::Color(bg)),
            text_color,
            border: border(border_color, 1.0, RADIUS),
            shadow: Shadow::default(),
            snap: true,
        }
    }

    fn disabled(p: &ColorPalette) -> button::Style {
        style(
            p.base.elevated,
            p.normal.surface.scale_alpha(0.7),
            p.base.border,
        )
    }

    /// Filled accent: the main action of a screen
    #[must_use]
    pub fn Primary(theme: &Theme, status: button::Status) -> button::Style {
        let p = theme.palette();
        let accent = p.normal.primary;
        match status {
            button::Status::Active => button::Style {
                shadow: soft_shadow(&p, 0.15),
                ..style(accent, Color::WHITE, accent)
            },
            button::Status::Hovered => {
                let c = mix(accent, Color::WHITE, 0.12);
                button::Style {
                    shadow: soft_shadow(&p, 0.25),
                    ..style(c, Color::WHITE, c)
                }
            }
            button::Status::Pressed => {
                let c = mix(accent, Color::BLACK, 0.12);
                style(c, Color::WHITE, c)
            }
            button::Status::Disabled => disabled(&p),
        }
    }

    /// Neutral outlined button: everything that isn't the main action
    #[must_use]
    pub fn Secondary(theme: &Theme, status: button::Status) -> button::Style {
        let p = theme.palette();
        match status {
            button::Status::Active => style(p.base.elevated, p.bright.surface, p.base.border),
            button::Status::Hovered => style(
                mix(p.base.elevated, p.bright.primary, 0.08),
                p.bright.surface,
                mix(p.base.border, p.bright.primary, 0.55),
            ),
            button::Status::Pressed => style(
                mix(p.base.elevated, p.bright.primary, 0.16),
                p.bright.surface,
                p.bright.primary,
            ),
            button::Status::Disabled => disabled(&p),
        }
    }

    /// Navigation tab of the screen currently shown
    #[must_use]
    pub fn NavActive(theme: &Theme, status: button::Status) -> button::Style {
        let p = theme.palette();
        let a = if matches!(status, button::Status::Hovered) {
            0.24
        } else {
            0.18
        };
        style(
            p.bright.primary.scale_alpha(a),
            p.bright.primary,
            p.bright.primary.scale_alpha(0.5),
        )
    }

    /// Navigation tab of a screen not currently shown
    #[must_use]
    pub fn NavInactive(theme: &Theme, status: button::Status) -> button::Style {
        let p = theme.palette();
        match status {
            button::Status::Hovered | button::Status::Pressed => {
                style(p.base.elevated, p.bright.surface, p.base.elevated)
            }
            button::Status::Active | button::Status::Disabled => {
                style(Color::TRANSPARENT, p.normal.surface, Color::TRANSPARENT)
            }
        }
    }

    /// Soft tinted pill (used for per-package actions)
    fn tinted(p: &ColorPalette, c: Color, status: button::Status) -> button::Style {
        match status {
            button::Status::Active => style(c.scale_alpha(0.12), c, c.scale_alpha(0.35)),
            button::Status::Hovered => style(c.scale_alpha(0.22), c, c.scale_alpha(0.7)),
            button::Status::Pressed => style(c.scale_alpha(0.32), c, c),
            button::Status::Disabled => style(
                p.base.elevated,
                p.normal.surface.scale_alpha(0.6),
                p.base.border,
            ),
        }
    }

    /// Green call-to-action: app self-update
    #[must_use]
    pub fn SelfUpdate(theme: &Theme, status: button::Status) -> button::Style {
        let p = theme.palette();
        let c = p.bright.secondary;
        match status {
            button::Status::Hovered => {
                let h = mix(c, Color::WHITE, 0.12);
                style(h, Color::BLACK, h)
            }
            button::Status::Disabled => disabled(&p),
            button::Status::Active | button::Status::Pressed => style(c, Color::BLACK, c),
        }
    }

    #[must_use]
    pub fn RestorePackage(theme: &Theme, status: button::Status) -> button::Style {
        let p = theme.palette();
        tinted(&p, p.bright.secondary, status)
    }

    #[must_use]
    pub fn UninstallPackage(theme: &Theme, status: button::Status) -> button::Style {
        let p = theme.palette();
        tinted(&p, p.bright.error, status)
    }

    #[allow(
        dead_code,
        reason = "Style exposed for disabled state buttons in some contexts"
    )]
    #[must_use]
    pub fn Unavailable(theme: &Theme, status: button::Status) -> button::Style {
        UninstallPackage(theme, status)
    }

    /// A row of the package list
    #[must_use]
    pub fn NormalPackage(theme: &Theme, status: button::Status) -> button::Style {
        let p = theme.palette();
        match status {
            button::Status::Hovered | button::Status::Pressed => style(
                mix(p.base.foreground, p.bright.primary, 0.06),
                p.bright.surface,
                mix(p.base.border, p.bright.primary, 0.4),
            ),
            button::Status::Active | button::Status::Disabled => {
                style(p.base.foreground, p.bright.surface, p.base.border)
            }
        }
    }

    /// The package row whose description is shown
    #[must_use]
    pub fn SelectedPackage(theme: &Theme, _status: button::Status) -> button::Style {
        let p = theme.palette();
        style(
            mix(p.base.foreground, p.bright.primary, 0.14),
            p.bright.surface,
            p.bright.primary.scale_alpha(0.8),
        )
    }

    #[allow(dead_code, reason = "Used in views where buttons must be invisible")]
    #[must_use]
    pub fn Hidden(_: &Theme, _: button::Status) -> button::Style {
        button::Style {
            background: Some(Background::Color(Color::TRANSPARENT)),
            text_color: Color::TRANSPARENT,
            border: border(Color::TRANSPARENT, 0.0, 0.0),
            shadow: Shadow::default(),
            snap: true,
        }
    }
}

pub mod Scrollable {
    use super::*;

    fn rails(scroller_color: Color) -> (scrollable::Rail, scrollable::Rail) {
        let rail = scrollable::Rail {
            background: Some(Background::Color(Color::TRANSPARENT)),
            border: border(Color::TRANSPARENT, 0.0, 6.0),
            scroller: scrollable::Scroller {
                background: Background::Color(scroller_color),
                border: border(Color::TRANSPARENT, 0.0, 6.0),
            },
        };
        (rail, rail)
    }

    fn autoscroll(p: ColorPalette) -> scrollable::AutoScroll {
        scrollable::AutoScroll {
            background: Background::Color(p.base.elevated.scale_alpha(0.9)),
            border: border(p.base.border, 1.0, RADIUS),
            shadow: Shadow::default(),
            icon: p.bright.surface,
        }
    }

    fn themed(theme: &Theme, status: scrollable::Status) -> scrollable::Style {
        let p = theme.palette();
        let active = matches!(
            status,
            scrollable::Status::Hovered { .. } | scrollable::Status::Dragged { .. }
        );
        let (v, h) = rails(if active {
            p.normal.surface.scale_alpha(0.8)
        } else {
            p.base.border
        });
        scrollable::Style {
            container: container::Style::default(),
            vertical_rail: v,
            horizontal_rail: h,
            gap: Some(Background::Color(Color::TRANSPARENT)),
            auto_scroll: autoscroll(p),
        }
    }

    #[must_use]
    pub fn Description(theme: &Theme, status: scrollable::Status) -> scrollable::Style {
        themed(theme, status)
    }

    #[must_use]
    pub fn Packages(theme: &Theme, status: scrollable::Status) -> scrollable::Style {
        themed(theme, status)
    }
}

pub mod CheckBox {
    use super::*;

    fn themed(p: &ColorPalette, status: checkbox::Status, enabled: bool) -> checkbox::Style {
        let (checked, hovered) = match status {
            checkbox::Status::Active { is_checked } | checkbox::Status::Disabled { is_checked } => {
                (is_checked, false)
            }
            checkbox::Status::Hovered { is_checked } => (is_checked, true),
        };
        let accent = if enabled {
            p.normal.primary
        } else {
            p.normal.surface.scale_alpha(0.6)
        };
        checkbox::Style {
            background: Background::Color(if checked { accent } else { p.base.elevated }),
            icon_color: Color::WHITE,
            border: border(
                if checked || (hovered && enabled) {
                    accent
                } else {
                    p.base.border
                },
                1.0,
                5.0,
            ),
            text_color: Some(if enabled {
                p.bright.surface
            } else {
                p.normal.surface
            }),
        }
    }

    #[must_use]
    pub fn PackageEnabled(theme: &Theme, status: checkbox::Status) -> checkbox::Style {
        themed(&theme.palette(), status, true)
    }

    #[must_use]
    pub fn PackageDisabled(theme: &Theme, status: checkbox::Status) -> checkbox::Style {
        themed(&theme.palette(), status, false)
    }

    #[must_use]
    pub fn SettingsEnabled(theme: &Theme, status: checkbox::Status) -> checkbox::Style {
        themed(&theme.palette(), status, true)
    }

    #[must_use]
    pub fn SettingsDisabled(theme: &Theme, status: checkbox::Status) -> checkbox::Style {
        themed(&theme.palette(), status, false)
    }
}

pub mod Text {
    use super::*;

    #[must_use]
    pub fn Default(theme: &Theme) -> text::Style {
        let _ = theme;
        text::Style::default()
    }

    #[must_use]
    pub fn Ok(theme: &Theme) -> text::Style {
        let p = theme.palette();
        text::Style {
            color: Some(p.bright.secondary),
        }
    }

    #[must_use]
    pub fn Danger(theme: &Theme) -> text::Style {
        let p = theme.palette();
        text::Style {
            color: Some(p.bright.error),
        }
    }

    #[must_use]
    pub fn Commentary(theme: &Theme) -> text::Style {
        let p = theme.palette();
        text::Style {
            color: Some(p.normal.surface),
        }
    }

    /// Accent-colored text (brand, highlights)
    #[must_use]
    pub fn Accent(theme: &Theme) -> text::Style {
        let p = theme.palette();
        text::Style {
            color: Some(p.bright.primary),
        }
    }

    #[allow(
        dead_code,
        reason = "Convenience factory used by dynamic text coloring"
    )]
    pub fn Color(c: Color) -> impl Fn(&Theme) -> text::Style {
        move |_t: &Theme| text::Style { color: Some(c) }
    }
}

// Unit tests
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_palette() {
        for theme in Theme::ALL {
            let palette = theme.palette();
            assert_ne!(palette.base.background, palette.base.foreground);
            assert_ne!(palette.base.foreground, palette.base.border);
            assert_ne!(palette.bright.primary, palette.bright.error);
            assert_ne!(palette.bright.secondary, palette.bright.error);
            assert_ne!(palette.normal.surface, palette.bright.surface);
        }
    }

    /// WCAG relative luminance
    fn luminance(c: Color) -> f32 {
        let lin = |v: f32| {
            if v <= 0.040_45 {
                v / 12.92
            } else {
                ((v + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * lin(c.r) + 0.7152 * lin(c.g) + 0.0722 * lin(c.b)
    }

    fn contrast(a: Color, b: Color) -> f32 {
        let (la, lb) = (luminance(a), luminance(b));
        (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
    }

    /// Text must stay readable (WCAG AA) on cards in every theme.
    #[test]
    fn text_contrast() {
        for theme in Theme::ALL {
            let p = theme.palette();
            for bg in [p.base.background, p.base.foreground, p.base.elevated] {
                assert!(contrast(p.bright.surface, bg) >= 7.0, "{theme}: body text");
                assert!(contrast(p.normal.surface, bg) >= 4.5, "{theme}: muted text");
            }
            assert!(
                contrast(Color::WHITE, p.normal.primary) >= 4.5,
                "{theme}: text on primary button"
            );
            assert!(
                contrast(p.bright.primary, p.base.foreground) >= 3.0,
                "{theme}: accent on cards"
            );
            assert!(
                contrast(p.bright.error, p.base.foreground) >= 3.0,
                "{theme}: danger"
            );
            assert!(
                contrast(p.bright.secondary, p.base.foreground) >= 3.0,
                "{theme}: success"
            );
        }
    }
}
