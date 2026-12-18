use rusqlite::Connection;

use crate::error::DatabaseError;

pub const CURRENT_SCHEMA_VERSION: i64 = 6;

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

    // Version 5: persistent, versioned conversation contexts.
    let current_version: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;

    if current_version < 5 {
        let transaction = connection.unchecked_transaction()?;

        transaction.execute_batch(
            "
        CREATE TABLE conversation_contexts (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            conversation_id INTEGER NOT NULL,
            version INTEGER NOT NULL,
            content TEXT NOT NULL,
            estimated_tokens INTEGER NOT NULL DEFAULT 0,
            created_at INTEGER NOT NULL,
            is_active INTEGER NOT NULL DEFAULT 0,

            FOREIGN KEY(conversation_id)
                REFERENCES conversations(id)
                ON DELETE CASCADE,

            UNIQUE(conversation_id, version)
        );

        CREATE INDEX idx_conversation_contexts_conversation
        ON conversation_contexts(conversation_id, version DESC);

        CREATE UNIQUE INDEX idx_conversation_contexts_active
        ON conversation_contexts(conversation_id)
        WHERE is_active = 1;

        PRAGMA user_version = 5;
        ",
        )?;

        transaction.commit()?;
    }

    // Version 6: persistent, individually prioritized context items.
    let current_version: i64 = connection.query_row("PRAGMA user_version", [], |row| row.get(0))?;

    if current_version < 6 {
        let transaction = connection.unchecked_transaction()?;

        transaction.execute_batch(
            "
            CREATE TABLE context_items (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                conversation_id INTEGER NOT NULL,
                message_id INTEGER NOT NULL UNIQUE,
                priority TEXT NOT NULL DEFAULT 'medium'
                    CHECK(priority IN ('high', 'medium', 'low', 'exclude')),
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL,

                FOREIGN KEY(conversation_id)
                    REFERENCES conversations(id)
                    ON DELETE CASCADE,

                FOREIGN KEY(message_id)
                    REFERENCES messages(id)
                    ON DELETE CASCADE
            );

            CREATE INDEX idx_context_items_conversation
            ON context_items(conversation_id, id);

            CREATE INDEX idx_context_items_priority
            ON context_items(conversation_id, priority);

            INSERT INTO context_items (
                conversation_id,
                message_id,
                priority,
                created_at,
                updated_at
            )
            SELECT
                conversation_id,
                id,
                'medium',
                created_at,
                created_at
            FROM messages
            WHERE role != 'system';

            PRAGMA user_version = 6;
            ",
        )?;

        transaction.commit()?;
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use rusqlite::Connection;

    #[test]
    fn migrates_version_three_database_to_six() {
        let connection = Connection::open_in_memory().unwrap();

        connection
            .execute_batch(
                "
            CREATE TABLE conversations (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                title TEXT NOT NULL DEFAULT 'New Chat',
                created_at INTEGER NOT NULL,
                updated_at INTEGER NOT NULL
            );

            CREATE TABLE messages (
                id INTEGER PRIMARY KEY AUTOINCREMENT,
                conversation_id INTEGER NOT NULL,
                role TEXT NOT NULL,
                content TEXT NOT NULL,
                created_at INTEGER NOT NULL
            );

            INSERT INTO conversations
                (id, title, created_at, updated_at)
            VALUES (1, 'Existing Chat', 100, 100);

            INSERT INTO messages
                (id, conversation_id, role, content, created_at)
            VALUES (1, 1, 'user', 'Existing message', 100);

            PRAGMA user_version = 3;
            ",
            )
            .unwrap();

        initialize(&connection).unwrap();

        let version: i64 = connection
            .query_row("PRAGMA user_version", [], |row| row.get(0))
            .unwrap();

        assert_eq!(version, 6);

        let message: (String, Option<String>, Option<String>) = connection
            .query_row(
                "SELECT content, tool_calls_json, tool_name
                 FROM messages WHERE id = 1",
                [],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap();

        let exists: bool = connection
            .query_row(
                "
        SELECT EXISTS (
            SELECT 1 FROM sqlite_master
            WHERE type = 'table'
            AND name = 'context_items'
        )
        ",
                [],
                |row| row.get(0),
            )
            .unwrap();

        assert!(exists);
        assert_eq!(message.0, "Existing message");
        assert_eq!(message.1, None);
        assert_eq!(message.2, None);
    }
}

#[test]
fn creates_conversation_contexts_table() {
    let database = crate::Database::open(":memory:").unwrap();

    let exists: bool = database
        .connection
        .query_row(
            "
        SELECT EXISTS (
            SELECT 1
            FROM sqlite_master
            WHERE type = 'table'
            AND name = 'conversation_contexts'
        )
        ",
            [],
            |row| row.get(0),
        )
        .unwrap();

    assert!(exists);
}
