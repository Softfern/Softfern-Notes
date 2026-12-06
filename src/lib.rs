//! Softfern Notes — simple software for everyone.
//!
//! The crate is split into a reusable library and a thin binary entry point.
//! This keeps database, service and UI logic testable without starting a GUI.

pub mod app;
pub mod config;
pub mod database;
pub mod models;
pub mod platform;
pub mod services;
pub mod shortcuts;
pub mod themes;
pub mod tray;
pub mod ui;
pub mod utils;

use std::fmt;
use std::path::PathBuf;

/// Application metadata. Change these values when the official repository is
/// established; no network request is ever made unless the user asks for an
/// update check.
pub const APP_NAME: &str = "Softfern Notes";
pub const APP_ORGANIZATION: &str = "Softfern";
pub const APP_SLOGAN: &str = "Simple software for everyone.";
pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
pub const APP_IDENTIFIER: &str = "com.softfern.notes";
pub const APP_DESCRIPTION: &str =
    "A fast, private, open-source desktop notes application built with Rust and Iced.";
pub const DEFAULT_REPOSITORY: &str = "https://github.com/Softfern/Softfern-Notes";

/// Application identity shared by the About page, diagnostics, and packaging.
pub fn metadata() -> softfern_core::AppMetadata {
    softfern_core::AppMetadata::new(
        APP_NAME,
        APP_VERSION,
        APP_IDENTIFIER,
        APP_ORGANIZATION,
    )
    .with_description(APP_DESCRIPTION)
    .with_repository(DEFAULT_REPOSITORY)
    .with_license("MIT")
    .with_copyright("Copyright 2026 Softfern")
}

pub type Result<T> = std::result::Result<T, SoftfernError>;

/// All recoverable errors are represented here and shown to the user in a
/// readable form. Technical details are additionally logged with `tracing`.
#[derive(Debug)]
pub enum SoftfernError {
    Database(String),
    Io(std::io::Error),
    Json(serde_json::Error),
    Config(String),
    Import(String),
    Export(String),
    Backup(String),
    Network(String),
    Platform(String),
    InvalidInput(String),
}

impl fmt::Display for SoftfernError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Database(message) => write!(f, "Database error: {message}"),
            Self::Io(error) => write!(f, "File system error: {error}"),
            Self::Json(error) => write!(f, "Invalid JSON: {error}"),
            Self::Config(message) => write!(f, "Settings error: {message}"),
            Self::Import(message) => write!(f, "Import failed: {message}"),
            Self::Export(message) => write!(f, "Export failed: {message}"),
            Self::Backup(message) => write!(f, "Backup error: {message}"),
            Self::Network(message) => write!(f, "Network error: {message}"),
            Self::Platform(message) => {
                write!(f, "Platform feature unavailable: {message}")
            }
            Self::InvalidInput(message) => write!(f, "Invalid input: {message}"),
        }
    }
}

impl std::error::Error for SoftfernError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io(error) => Some(error),
            Self::Json(error) => Some(error),
            _ => None,
        }
    }
}

impl From<std::io::Error> for SoftfernError {
    fn from(value: std::io::Error) -> Self {
        Self::Io(value)
    }
}

impl From<serde_json::Error> for SoftfernError {
    fn from(value: serde_json::Error) -> Self {
        Self::Json(value)
    }
}

impl From<rusqlite::Error> for SoftfernError {
    fn from(value: rusqlite::Error) -> Self {
        Self::Database(value.to_string())
    }
}

/// Returns the directory used for all application data.
pub fn data_dir() -> Result<PathBuf> {
    dirs::data_dir()
        .map(|dir| dir.join("softfern-notes"))
        .ok_or_else(|| SoftfernError::Platform("No data directory available".to_owned()))
}

pub fn config_path() -> Result<PathBuf> {
    Ok(data_dir()?.join("config.json"))
}

pub fn database_path() -> Result<PathBuf> {
    Ok(data_dir()?.join("softfern-notes.db"))
}

pub fn backup_dir() -> Result<PathBuf> {
    Ok(data_dir()?.join("backups"))
}

pub fn log_path() -> Result<PathBuf> {
    Ok(data_dir()?.join("logs").join("softfern-notes.log"))
}
