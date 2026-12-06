//! Configuration persisted as a single JSON file in the application data dir.
//!
//! Persistence, validation, migration, atomic writes, and corrupt-file
//! recovery are provided by [`softfern_core::config`]. Invalid or outdated
//! files never crash the application: the broken file is preserved and sane
//! defaults are used.

use std::path::Path;

use serde::{Deserialize, Serialize};
use softfern_core::config::{ConfigFormat, ConfigManager, ConfigSchema};
use tracing::{info, warn};

use crate::{Result, SoftfernError, config_path, data_dir};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemeMode {
    Light,
    Dark,
    #[default]
    System,
}

impl ThemeMode {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Light => "Light",
            Self::Dark => "Dark",
            Self::System => "System",
        }
    }

    pub const fn all() -> &'static [Self] {
        &[Self::Light, Self::Dark, Self::System]
    }
}

impl std::fmt::Display for ThemeMode {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(self.label())
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct GeneralSettings {
    pub launch_on_startup: bool,
    pub minimize_to_tray: bool,
    pub restore_open_notes: bool,
    pub default_title: String,
    pub default_color: String,
    /// Debounce delay in milliseconds.
    pub autosave_ms: u64,
    pub confirm_delete: bool,
    pub language: String,
}

impl Default for GeneralSettings {
    fn default() -> Self {
        Self {
            launch_on_startup: false,
            minimize_to_tray: true,
            restore_open_notes: true,
            default_title: "Untitled note".to_owned(),
            default_color: "#F1F5EC".to_owned(),
            autosave_ms: 800,
            confirm_delete: true,
            language: "System".to_owned(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppearanceSettings {
    pub theme: ThemeMode,
    /// Hex colour used for selection and primary actions.
    pub accent: String,
    pub font_family: String,
    pub font_size: u16,
    pub ui_scale: f32,
    pub window_opacity: f32,
    pub animations: bool,
    pub compact: bool,
    /// Strengthens borders and muted text throughout the interface.
    pub high_contrast: bool,
}

impl Default for AppearanceSettings {
    fn default() -> Self {
        Self {
            theme: ThemeMode::System,
            accent: "#2F7044".to_owned(),
            font_family: "SansSerif".to_owned(),
            font_size: 14,
            ui_scale: 1.0,
            window_opacity: 1.0,
            animations: true,
            compact: false,
            high_contrast: false,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct EditorSettings {
    pub word_wrap: bool,
    pub show_word_count: bool,
    pub show_char_count: bool,
    pub markdown_preview: bool,
    pub line_spacing: f32,
    pub font_family: String,
    pub font_size: u16,
    pub default_markdown: bool,
}

impl Default for EditorSettings {
    fn default() -> Self {
        Self {
            word_wrap: true,
            show_word_count: true,
            show_char_count: false,
            markdown_preview: false,
            line_spacing: 1.35,
            font_family: "SansSerif".to_owned(),
            font_size: 14,
            default_markdown: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct DataSettings {
    pub automatic_backups: bool,
    /// Hours between automatic backups.
    pub backup_interval_hours: u64,
    pub backup_location: Option<String>,
    pub last_backup: Option<String>,
}

impl Default for DataSettings {
    fn default() -> Self {
        Self {
            automatic_backups: false,
            backup_interval_hours: 24,
            backup_location: None,
            last_backup: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct Config {
    pub general: GeneralSettings,
    pub appearance: AppearanceSettings,
    pub editor: EditorSettings,
    pub data: DataSettings,
    /// User-editable shortcut map: action id -> human readable key combo.
    pub shortcuts: std::collections::BTreeMap<String, String>,
    /// Empty disables optional update checks and issue links.
    pub repository_url: String,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            general: GeneralSettings::default(),
            appearance: AppearanceSettings::default(),
            editor: EditorSettings::default(),
            data: DataSettings::default(),
            shortcuts: crate::shortcuts::defaults(),
            repository_url: crate::DEFAULT_REPOSITORY.to_owned(),
        }
    }
}

impl ConfigSchema for Config {
    // Version 0 keeps compatibility with the existing unversioned settings file.
    // Softfern Config still provides atomic writes and corrupt-file recovery.
}

impl Config {
    fn manager(path: &Path) -> ConfigManager<Self> {
        ConfigManager::new(path.to_path_buf(), ConfigFormat::Json, Self::default())
    }

    pub fn load() -> Self {
        let path = match config_path() {
            Ok(path) => path,
            Err(error) => {
                warn!("Cannot resolve config path: {error}");
                return Self::default();
            }
        };
        Self::load_from(&path)
    }

    pub fn load_from(path: &Path) -> Self {
        match Self::manager(path).load() {
            Ok(loaded) => {
                if let Some(error) = loaded.recovered_error {
                    warn!("Recovered invalid settings: {error}");
                }
                if let Some(backup) = loaded.backup {
                    warn!("Preserved invalid settings at {}", backup.display());
                }
                let mut config = loaded.config;
                config.sanitize();
                info!("Loaded settings from {}", path.display());
                config
            }
            Err(error) => {
                warn!("Could not load settings: {error}");
                Self::default()
            }
        }
    }

    pub fn save(&self) -> Result<()> {
        self.save_to(&config_path()?)
    }

    pub fn save_to(&self, path: &Path) -> Result<()> {
        Self::manager(path)
            .save(self)
            .map_err(|error| SoftfernError::Config(error.to_string()))
    }

    /// Clamps values to ranges that are safe for the renderer and database.
    pub fn sanitize(&mut self) {
        self.general.autosave_ms = self.general.autosave_ms.clamp(200, 60_000);
        if self.general.default_title.trim().is_empty() {
            self.general.default_title = "Untitled note".to_owned();
        }
        if !is_hex_color(&self.general.default_color) {
            self.general.default_color = "#F1F5EC".to_owned();
        }
        if !is_hex_color(&self.appearance.accent) {
            self.appearance.accent = "#2F7044".to_owned();
        }
        self.appearance.font_size = self.appearance.font_size.clamp(10, 28);
        self.appearance.ui_scale = self.appearance.ui_scale.clamp(0.75, 2.0);
        self.appearance.window_opacity = self.appearance.window_opacity.clamp(0.35, 1.0);
        self.editor.font_size = self.editor.font_size.clamp(9, 32);
        self.editor.line_spacing = self.editor.line_spacing.clamp(1.0, 2.5);
        self.data.backup_interval_hours = self.data.backup_interval_hours.clamp(1, 720);

        for (action, combo) in &mut self.shortcuts {
            let canonical = crate::shortcuts::canonical_combo(combo);
            if canonical.is_none() {
                warn!("Ignoring invalid shortcut '{combo}' for {action}");
            }
            *combo = canonical.unwrap_or_else(|| {
                crate::shortcuts::defaults()
                    .get(action)
                    .cloned()
                    .unwrap_or_else(|| "Ctrl+N".to_owned())
            });
        }
        for (action, combo) in crate::shortcuts::defaults() {
            self.shortcuts.entry(action).or_insert(combo);
        }
    }

    pub fn reset() -> Self {
        let config = Self::default();
        if let Ok(path) = config_path()
            && let Err(error) = Self::manager(&path).reset()
        {
            warn!("Could not reset settings: {error}");
        }
        config
    }

    pub fn data_path(&self) -> Result<std::path::PathBuf> {
        data_dir()
    }
}

/// Accepts `#RGB` and `#RRGGBB` colours.
pub fn is_hex_color(value: &str) -> bool {
    let Some(value) = value.strip_prefix('#') else {
        return false;
    };
    matches!(value.len(), 3 | 6) && value.chars().all(|c| c.is_ascii_hexdigit())
}

/// Converts `#RGB` / `#RRGGBB` into an Iced colour.
pub fn parse_color(value: &str) -> iced::Color {
    let hex = value.strip_prefix('#').unwrap_or(value);
    let expand = |s: &str| -> u8 { u8::from_str_radix(s, 16).unwrap_or(0) };
    let (r, g, b) = match hex.len() {
        3 => {
            let chars: Vec<char> = hex.chars().collect();
            (
                expand(&format!("{}{}", chars[0], chars[0])),
                expand(&format!("{}{}", chars[1], chars[1])),
                expand(&format!("{}{}", chars[2], chars[2])),
            )
        }
        6 => (expand(&hex[0..2]), expand(&hex[2..4]), expand(&hex[4..6])),
        _ => (0, 0, 0),
    };
    iced::Color::from_rgb8(r, g, b)
}

/// Formats a colour as `#RRGGBB`.
pub fn color_to_hex(color: iced::Color) -> String {
    format!(
        "#{:02X}{:02X}{:02X}",
        (color.r * 255.0).round() as u8,
        (color.g * 255.0).round() as u8,
        (color.b * 255.0).round() as u8
    )
}

/// Validates that the configured repository is an HTTPS GitHub URL before it
/// is used for update checks or issue reporting.
pub fn repository_url(config: &Config) -> Option<String> {
    let url = config.repository_url.trim();
    if url.starts_with("https://github.com/")
        && url.trim_end_matches('/').split('/').count() >= 5
    {
        Some(url.trim_end_matches('/').to_owned())
    } else {
        None
    }
}

pub fn validate_repository_url(value: &str) -> Result<String> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return Ok(String::new());
    }
    if repository_url(&Config {
        repository_url: trimmed.to_owned(),
        ..Config::default()
    })
    .is_some()
    {
        Ok(trimmed.trim_end_matches('/').to_owned())
    } else {
        Err(SoftfernError::InvalidInput(
            "Enter an https://github.com/owner/repository URL".to_owned(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn config_roundtrip_and_sanitize() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        let mut config = Config::default();
        config.appearance.font_size = 200;
        config.appearance.accent = "not-a-color".to_owned();
        config.sanitize();
        assert_eq!(config.appearance.font_size, 28);
        assert!(is_hex_color(&config.appearance.accent));

        config.save_to(&path).unwrap();
        let loaded = Config::load_from(&path);
        assert_eq!(loaded.appearance.accent, config.appearance.accent);
        assert_eq!(loaded.general.default_title, "Untitled note");
        assert!(!loaded.appearance.high_contrast);
    }

    #[test]
    fn invalid_config_keeps_defaults_and_backup() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.json");
        std::fs::write(&path, "{ this is not json").unwrap();
        let config = Config::load_from(&path);
        assert_eq!(config.appearance.theme, ThemeMode::System);
        let backup_exists = std::fs::read_dir(dir.path())
            .unwrap()
            .filter_map(std::result::Result::ok)
            .any(|entry| entry.file_name().to_string_lossy().contains(".corrupt-"));
        assert!(backup_exists);
    }

    #[test]
    fn colors_parse() {
        let color = parse_color("#3F7D5A");
        assert!((color.r - 63.0 / 255.0).abs() < 0.01);
        assert!(is_hex_color("#abc"));
        assert!(!is_hex_color("abc"));
        assert_eq!(color_to_hex(parse_color("#123456")), "#123456");
    }

    #[test]
    fn repository_validation() {
        let config = Config {
            repository_url: "https://github.com/softfern/softfern-notes".to_owned(),
            ..Config::default()
        };
        assert!(repository_url(&config).is_some());
        assert!(validate_repository_url("https://example.com/x/y").is_err());
    }
}
