use std::path::Path;

use rusqlite::Connection;

use crate::error::DatabaseError;

pub struct Database {
    pub(crate) connection: Connection,
}

impl Database {
    pub fn open(path: impl AsRef<Path>) -> Result<Self, DatabaseError> {
        let connection = Connection::open(path)?;

        connection.execute_batch("PRAGMA foreign_keys = ON;")?;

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
