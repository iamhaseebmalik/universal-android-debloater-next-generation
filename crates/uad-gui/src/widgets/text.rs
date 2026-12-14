#![allow(
    clippy::disallowed_types,
    reason = "this is the replacement that enforces advanced shaping for disallowed [`iced::widget::Text`]"
)]

use crate::theme::Theme;
use iced::advanced::text::IntoFragment;
use iced::widget;

// Creates a new Text widget with advanced shaping.
pub fn text<'a>(text: impl IntoFragment<'a>) -> widget::Text<'a, Theme> {
    widget::Text::new(text).shaping(iced::widget::text::Shaping::Advanced)
}

/// Bold font, for headings and the app name.
///
/// A named family is required: asking for a bold *generic* sans-serif
/// makes font matching fall back to a monospace font on some systems.
pub const BOLD: iced::Font = iced::Font {
    family: iced::font::Family::Name(if cfg!(target_os = "macos") {
        "Helvetica Neue"
    } else if cfg!(target_os = "windows") {
        "Segoe UI"
    } else {
        // same as the app's default font on Linux, see `gui.rs`
        "Adwaita Sans"
    }),
    weight: iced::font::Weight::Bold,
    ..iced::Font::DEFAULT
};

/// Section heading
pub fn heading<'a>(t: impl IntoFragment<'a>) -> widget::Text<'a, Theme> {
    text(t).size(20).font(BOLD)
}

/// Sub-section heading
pub fn subheading<'a>(t: impl IntoFragment<'a>) -> widget::Text<'a, Theme> {
    text(t).size(16).font(BOLD)
}
