pub mod migrations;
pub mod repository;

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use rusqlite::Connection;
use tracing::{info, warn};

use crate::Result;

/// Thin wrapper around the local SQLite connection.
///
/// All SQL lives in this module and `repository`; the UI never talks to
/// SQLite directly.
pub struct Database {
    connection: Mutex<Connection>,
    path: PathBuf,
}

impl Database {
    /// Opens (or creates) a database at `path` and applies pending migrations.
    pub fn open(path: impl AsRef<Path>) -> Result<Self> {
        let path = path.as_ref().to_path_buf();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        info!("Opening database at {}", path.display());
        let connection = Connection::open(&path)?;
        connection.busy_timeout(std::time::Duration::from_secs(5))?;
        migrations::apply(&connection)?;
        Ok(Self {
            connection: Mutex::new(connection),
            path,
        })
    }

    /// Creates an in-memory database. Useful for tests.
    pub fn in_memory() -> Result<Self> {
        let connection = Connection::open_in_memory()?;
        migrations::apply(&connection)?;
        Ok(Self {
            connection: Mutex::new(connection),
            path: PathBuf::from(":memory:"),
        })
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    /// Runs a closure with the connection. Lock poisoning is recovered from by
    /// using the inner guard: a panic in one caller must not make the rest of
    /// the application unusable.
    pub fn with<T>(&self, f: impl FnOnce(&Connection) -> Result<T>) -> Result<T> {
        let guard = match self.connection.lock() {
            Ok(guard) => guard,
            Err(poisoned) => {
                warn!("Database lock was poisoned; recovering");
                poisoned.into_inner()
            }
        };
        f(&guard)
    }
}
