use std::path::Path;
use std::time::Duration;

use rusqlite::Connection;

use crate::error::DatabaseError;

pub struct Database {
    pub(crate) connection: Connection,
}

impl Database {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, DatabaseError> {
        let path = path.as_ref();

        if path != Path::new(":memory:") {
            if let Some(parent) = path.parent()
                && !parent.as_os_str().is_empty()
            {
                std::fs::create_dir_all(parent)?;
            }
        }

        let connection = Connection::open(path)?;

        connection.busy_timeout(Duration::from_secs(5))?;

        connection.execute_batch(
            "
            PRAGMA foreign_keys = ON;
            PRAGMA journal_mode = WAL;
            PRAGMA synchronous = NORMAL;
            ",
        )?;

        let database = Self { connection };

        database.initialize()?;

        Ok(database)
    }

    pub fn initialize(&self) -> Result<(), DatabaseError> {
        crate::schema::initialize(&self.connection)
    }

    pub fn open_default() -> Result<Self, DatabaseError> {
        let path = crate::database_path()?;
        Self::open(path)
    }

    pub fn schema_version(&self) -> Result<i64, DatabaseError> {
        Ok(self
            .connection
            .query_row("PRAGMA user_version", [], |row| row.get(0))?)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn creates_and_initializes_database() {
        let database = Database::open(":memory:").unwrap();

        assert!(database.initialize().is_ok());
    }

    #[test]
    fn initializes_schema_version() {
        let database = Database::open(":memory:").unwrap();

        let version: i64 = database
            .connection
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();

        assert_eq!(version, crate::CURRENT_SCHEMA_VERSION);
    }

    #[test]
    fn enables_foreign_keys() {
        let database = Database::open(":memory:").unwrap();

        let enabled: i64 = database
            .connection
            .query_row("PRAGMA foreign_keys", [], |row| row.get(0))
            .unwrap();

        assert_eq!(enabled, 1);
    }

    #[test]
    fn enables_wal_for_file_databases() {
        let directory =
            std::env::temp_dir().join(format!("evolveai-db-test-{}", std::process::id()));

        std::fs::create_dir_all(&directory).unwrap();

        let path = directory.join("test.db");
        let database = Database::open(&path).unwrap();

        let mode: String = database
            .connection
            .query_row("PRAGMA journal_mode", [], |row| row.get(0))
            .unwrap();

        assert_eq!(mode.to_lowercase(), "wal");

        drop(database);
        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn rejects_newer_schema_versions() {
        let connection = Connection::open_in_memory().unwrap();

        connection
            .execute_batch("PRAGMA user_version = 99;")
            .unwrap();

        let database = Database { connection };

        assert!(matches!(
            database.initialize(),
            Err(crate::DatabaseError::UnsupportedSchemaVersion(99))
        ));
    }
}
