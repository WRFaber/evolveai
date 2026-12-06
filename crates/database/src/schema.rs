use rusqlite::Connection;

use crate::error::DatabaseError;

pub const CURRENT_SCHEMA_VERSION: i64 = 2;

pub fn initialize(connection: &Connection) -> Result<(), DatabaseError> {
    let version: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;

    if version > CURRENT_SCHEMA_VERSION {
        return Err(DatabaseError::UnsupportedSchemaVersion(version));
    }

    if version < 2 {
        let transaction = connection.unchecked_transaction()?;

        transaction.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS hardware_profiles (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                created_at INTEGER NOT NULL,
                profile_json TEXT NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_hardware_profiles_created_at
            ON hardware_profiles(created_at);

            PRAGMA user_version = 2;
            ",
        )?;

        transaction.commit()?;
    }

    Ok(())
}
