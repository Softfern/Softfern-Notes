//! Theme resolution and shared widget styles.
//!
//! The palette is derived from the user's theme mode and accent colour. Iced
//! handles the underlying light/dark widget catalog; our styles only adjust
//! surfaces, borders and accent colours so the UI stays compact and neutral.

use iced::theme::Palette;
use iced::widget::{button, container, svg, text_input};
use iced::{Background, Border, Color, Shadow};

use crate::config::{ThemeMode, parse_color};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AppPalette {
    pub background: Color,
    pub surface: Color,
    pub elevated: Color,
    pub text: Color,
    pub muted: Color,
    pub border: Color,
    pub accent: Color,
    pub on_accent: Color,
    pub danger: Color,
    pub success: Color,
    pub compact: bool,
}

impl AppPalette {
    pub fn new(mode: ThemeMode, accent: &str, compact: bool) -> Self {
        let (background, surface, elevated, text, muted, border) = match mode {
            ThemeMode::Light => (
                hex("#F7F9F6"),
                hex("#FFFFFF"),
                hex("#EFF3EC"),
                hex("#1C2620"),
                hex("#61706A"),
                hex("#DCE4DC"),
            ),
            ThemeMode::Dark => (
                hex("#151A17"),
                hex("#1E2521"),
                hex("#283129"),
                hex("#EAF0EB"),
                hex("#9CA99F"),
                hex("#354039"),
            ),
            ThemeMode::System => (
                hex("#F7F9F6"),
                hex("#FFFFFF"),
                hex("#EFF3EC"),
                hex("#1C2620"),
                hex("#61706A"),
                hex("#DCE4DC"),
            ),
        };
        let accent_color = parse_color(accent);
        Self {
            background,
            surface,
            elevated,
            text,
            muted,
            border,
            accent: accent_color,
            on_accent: Color::WHITE,
            danger: hex("#B4483D"),
            success: hex("#3F7D5A"),
            compact,
        }
    }

    pub fn icc(self) -> Palette {
        Palette {
            background: self.background,
            primary: self.accent,
            success: self.success,
            danger: self.danger,
            warning: hex("#B78A32"),
            text: self.text,
        }
    }
}

/// Resolves a configured font family into an Iced font. Well-known families
/// map to generic families; named families are resolved by the native text
/// stack from installed system fonts.
pub fn font(family: &str) -> iced::Font {
    use iced::font::Family;
    match family.trim().to_ascii_lowercase().as_str() {
        "serif" => iced::Font {
            family: Family::Serif,
            ..iced::Font::DEFAULT
        },
        "mono" | "monospace" | "code" => iced::Font::MONOSPACE,
        "segoe ui" => iced::Font::with_name("Segoe UI"),
        "inter" => iced::Font::with_name("Inter"),
        "fira sans" => iced::Font::with_name("Fira Sans"),
        "consolas" => iced::Font::with_name("Consolas"),
        _ => iced::Font::DEFAULT,
    }
}

pub fn pad(top: u16, right: u16, bottom: u16, left: u16) -> iced::Padding {
    iced::Padding {
        top: f32::from(top),
        right: f32::from(right),
        bottom: f32::from(bottom),
        left: f32::from(left),
    }
}

pub fn hex(value: &str) -> Color {
    crate::config::parse_color(value)
}

pub fn iced_theme(mode: ThemeMode) -> iced::Theme {
    match mode {
        ThemeMode::Dark => iced::Theme::Dark,
        ThemeMode::Light | ThemeMode::System => iced::Theme::Light,
    }
}

/// Resolves the effective mode. `system_dark` comes from the OS subscription.
pub fn effective_mode(configured: ThemeMode, system_dark: bool) -> ThemeMode {
    match configured {
        ThemeMode::System if system_dark => ThemeMode::Dark,
        ThemeMode::System => ThemeMode::Light,
        other => other,
    }
}

fn border(color: Color, radius: f32) -> Border {
    Border {
        color,
        width: 1.0,
        radius: radius.into(),
    }
}

pub fn surface_style(palette: AppPalette, radius: f32) -> container::Style {
    container::Style {
        text_color: Some(palette.text),
        background: Some(Background::Color(palette.surface)),
        border: border(palette.border, radius),
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn background_style(palette: AppPalette) -> container::Style {
    container::Style {
        background: Some(Background::Color(palette.background)),
        text_color: Some(palette.text),
        ..container::Style::default()
    }
}

pub fn flat_style(color: Color, radius: f32) -> container::Style {
    container::Style {
        background: Some(Background::Color(color)),
        border: border(Color::TRANSPARENT, radius),
        ..container::Style::default()
    }
}

pub fn text_input_style(palette: AppPalette, focused: bool) -> text_input::Style {
    text_input::Style {
        background: Background::Color(palette.surface),
        border: border(
            if focused {
                palette.accent
            } else {
                palette.border
            },
            6.0,
        ),
        icon: palette.muted,
        placeholder: palette.muted,
        value: palette.text,
        selection: Color {
            a: 0.35,
            ..palette.accent
        },
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ButtonKind {
    Primary,
    Secondary,
    Ghost,
    Danger,
    Active,
}

pub fn button_style(
    palette: AppPalette,
    kind: ButtonKind,
    status: button::Status,
    radius: f32,
) -> button::Style {
    let hovered = matches!(status, button::Status::Hovered);
    let pressed = matches!(status, button::Status::Pressed);
    let disabled = matches!(status, button::Status::Disabled);
    let (background, text_color, border_color) = match kind {
        ButtonKind::Primary => (palette.accent, palette.on_accent, palette.accent),
        ButtonKind::Secondary => (
            if hovered || pressed {
                palette.elevated
            } else {
                palette.surface
            },
            palette.text,
            palette.border,
        ),
        ButtonKind::Ghost => (
            if hovered || pressed {
                palette.elevated
            } else {
                Color::TRANSPARENT
            },
            palette.text,
            Color::TRANSPARENT,
        ),
        ButtonKind::Danger => (
            if hovered || pressed {
                palette.danger
            } else {
                Color::TRANSPARENT
            },
            if hovered || pressed {
                Color::WHITE
            } else {
                palette.danger
            },
            Color::TRANSPARENT,
        ),
        ButtonKind::Active => (
            Color {
                a: 0.16,
                ..palette.accent
            },
            palette.accent,
            Color::TRANSPARENT,
        ),
    };
    let background = if disabled {
        palette.elevated
    } else {
        background
    };
    button::Style {
        background: if disabled {
            None
        } else {
            Some(Background::Color(background))
        },
        text_color: if disabled { palette.muted } else { text_color },
        border: border(border_color, radius),
        shadow: Shadow::default(),
        snap: true,
    }
}

pub fn icon_style(color: Color) -> svg::Style {
    svg::Style { color: Some(color) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effective_theme_resolution() {
        assert_eq!(effective_mode(ThemeMode::Dark, false), ThemeMode::Dark);
        assert_eq!(effective_mode(ThemeMode::System, true), ThemeMode::Dark);
        assert_eq!(effective_mode(ThemeMode::System, false), ThemeMode::Light);
        assert_eq!(effective_mode(ThemeMode::Light, true), ThemeMode::Light);
    }

    #[test]
    fn palettes_are_distinct() {
        let light = AppPalette::new(ThemeMode::Light, "#3F7D5A", false);
        let dark = AppPalette::new(ThemeMode::Dark, "#3F7D5A", false);
        assert_ne!(light.background, dark.background);
        assert_eq!(light.accent.r, 63.0 / 255.0);
    }
}
