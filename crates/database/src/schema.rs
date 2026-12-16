use rusqlite::Connection;

use crate::error::DatabaseError;

pub const CURRENT_SCHEMA_VERSION: i64 = 4;

pub fn initialize(connection: &Connection) -> Result<(), DatabaseError> {
    let version: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;

    if version > CURRENT_SCHEMA_VERSION {
        return Err(DatabaseError::UnsupportedSchemaVersion(version));
    }

    // Preserve the existing version 2 migration.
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

    // Version 3: persistent conversations and messages.
    let current_version: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;

    if current_version < 3 {
        let transaction = connection.unchecked_transaction()?;

        transaction.execute_batch(
            "
            CREATE TABLE IF NOT EXISTS conversations (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL DEFAULT 'New Chat',
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );

            CREATE INDEX IF NOT EXISTS idx_conversations_updated_at
            ON conversations(updated_at DESC);

            CREATE TABLE IF NOT EXISTS messages (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                conversation_id INTEGER NOT NULL,
                role TEXT NOT NULL
                    CHECK(role IN ('system', 'user', 'assistant', 'tool')),
                content TEXT NOT NULL,
                created_at INTEGER NOT NULL,

                FOREIGN KEY(conversation_id)
                    REFERENCES conversations(id)
                    ON DELETE CASCADE
            );

            CREATE INDEX IF NOT EXISTS idx_messages_conversation
            ON messages(conversation_id, id);

            PRAGMA user_version = 3;
            ",
        )?;

        transaction.commit()?;
    }

    // Version 4: preserve assistant tool calls and tool responses.
    let current_version: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;

    if current_version < 4 {
        let transaction = connection.unchecked_transaction()?;

        transaction.execute_batch(
            "
        ALTER TABLE messages
        ADD COLUMN tool_calls_json TEXT;

        ALTER TABLE messages
        ADD COLUMN tool_name TEXT;

        PRAGMA user_version = 4;
        ",
        )?;

        transaction.commit()?;
    }

    Ok(())
}
