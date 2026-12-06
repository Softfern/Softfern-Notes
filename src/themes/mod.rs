//! Softfern UI theme construction from persisted application settings.
//!
//! Softfern Notes does not keep its own palette or widget styles. The shared
//! design tokens in [`softfern_core::ui`] provide every colour, spacing value,
//! radius, font role, and accessibility preference used by the interface.

use softfern_core::ui::theme::{
    Accessibility, Motion, Radii, Spacing, Theme, ThemeMode as UiThemeMode,
    ThemePreference, Typography,
};

use crate::config::{Config, ThemeMode, parse_color};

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

/// Resolves the effective light or dark mode. `system_dark` comes from the OS
/// subscription.
pub fn effective_mode(configured: ThemeMode, system_dark: bool) -> UiThemeMode {
    let preference = match configured {
        ThemeMode::Light => ThemePreference::Light,
        ThemeMode::Dark => ThemePreference::Dark,
        ThemeMode::System => ThemePreference::System,
    };
    let system = if system_dark {
        UiThemeMode::Dark
    } else {
        UiThemeMode::Light
    };
    preference.resolve(system)
}

/// Builds the complete Softfern UI theme for the current settings.
pub fn theme(config: &Config, system_dark: bool) -> Theme {
    let appearance = &config.appearance;
    let mut theme = Theme::for_mode(effective_mode(appearance.theme, system_dark))
        .with_accent(parse_color(&appearance.accent));

    let regular = font(&appearance.font_family);
    let body_size = f32::from(appearance.font_size).clamp(10.0, 28.0);
    theme.typography = Typography {
        caption_size: (body_size - 2.0).max(9.0),
        body_size,
        label_size: (body_size - 1.0).max(9.0),
        title_size: body_size + 5.0,
        heading_size: body_size + 10.0,
        display_size: body_size + 18.0,
        // Keep one reliable weight for every role. Some Windows text stacks
        // substitute synthetic medium weights with glyphs from the wrong
        // fallback font; hierarchy comes from the size and colour scales.
        regular,
        medium: regular,
        semibold: regular,
        monospace: font("monospace"),
    };

    if appearance.compact {
        theme.spacing = Spacing {
            xs: 3.0,
            sm: 6.0,
            md: 9.0,
            lg: 12.0,
            xl: 18.0,
            xxl: 24.0,
            section: 32.0,
        };
        theme.radii = Radii {
            sm: 4.0,
            md: 6.0,
            lg: 9.0,
            xl: 12.0,
            pill: 999.0,
        };
    }

    theme.motion = Motion {
        enabled: appearance.animations,
        ..Motion::default()
    };
    theme.accessibility = Accessibility {
        reduced_motion: !appearance.animations,
        text_scale: 1.0,
        high_contrast: appearance.high_contrast,
        focus_visible: true,
    }
    .normalized();
    // Whole-interface scaling is handled by the native window scale factor,
    // so Softfern components stay on their normal token grid.
    theme.scale = 1.0;
    theme
}

/// Converts the application settings into the Iced catalog theme used by
/// built-in widgets such as text editors, sliders, and Markdown previews.
pub fn iced_theme(config: &Config, system_dark: bool) -> iced::Theme {
    theme(config, system_dark).iced_theme()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_respects_mode_and_accent() {
        let mut config = Config::default();
        config.appearance.theme = ThemeMode::Light;
        config.appearance.accent = "#2F7044".to_owned();
        let theme = theme(&config, true);
        assert_eq!(theme.mode, UiThemeMode::Light);
        assert!((theme.palette.accent.r - 47.0 / 255.0).abs() < 0.01);
    }

    #[test]
    fn high_contrast_and_reduced_motion_are_applied() {
        let mut config = Config::default();
        config.appearance.high_contrast = true;
        config.appearance.animations = false;
        let theme = theme(&config, false);
        assert!(theme.accessibility.high_contrast);
        assert!(theme.accessibility.reduced_motion);
        assert_eq!(theme.ui_palette().border, theme.palette.border_strong);
    }

    #[test]
    fn system_mode_follows_the_operating_system() {
        assert_eq!(effective_mode(ThemeMode::System, true), UiThemeMode::Dark);
        assert_eq!(effective_mode(ThemeMode::System, false), UiThemeMode::Light);
        assert_eq!(effective_mode(ThemeMode::Dark, false), UiThemeMode::Dark);
        assert_eq!(effective_mode(ThemeMode::Light, true), UiThemeMode::Light);
    }
}
