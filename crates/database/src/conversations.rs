use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};

use crate::{Database, DatabaseError};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct Conversation {
    pub id: i64,
    pub title: String,
    pub created_at: i64,
    pub updated_at: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConversationMessage {
    pub id: i64,
    pub conversation_id: i64,
    pub role: String,
    pub content: String,
    pub created_at: i64,
    pub tool_calls_json: Option<String>,
    pub tool_name: Option<String>,
}

fn timestamp() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        .min(i64::MAX as u64) as i64
}

impl Database {
    pub fn create_conversation(&self, title: Option<&str>) -> Result<Conversation, DatabaseError> {
        let now = timestamp();

        let title = title
            .map(str::trim)
            .filter(|title| !title.is_empty())
            .unwrap_or("New Chat");

        self.connection.execute(
            "
            INSERT INTO conversations (title, created_at, updated_at)
            VALUES (?1, ?2, ?2)
            ",
            params![title, now],
        )?;

        self.get_conversation(self.connection.last_insert_rowid())?
            .ok_or_else(|| DatabaseError::Sqlite(rusqlite::Error::QueryReturnedNoRows))
    }

    pub fn get_conversation(&self, id: i64) -> Result<Option<Conversation>, DatabaseError> {
        self.connection
            .query_row(
                "
                SELECT id, title, created_at, updated_at
                FROM conversations
                WHERE id = ?1
                ",
                [id],
                |row| {
                    Ok(Conversation {
                        id: row.get(0)?,
                        title: row.get(1)?,
                        created_at: row.get(2)?,
                        updated_at: row.get(3)?,
                    })
                },
            )
            .optional()
            .map_err(DatabaseError::from)
    }

    pub fn list_conversations(&self) -> Result<Vec<Conversation>, DatabaseError> {
        let mut statement = self.connection.prepare(
            "
            SELECT id, title, created_at, updated_at
            FROM conversations
            ORDER BY updated_at DESC, id DESC
            ",
        )?;

        let rows = statement.query_map([], |row| {
            Ok(Conversation {
                id: row.get(0)?,
                title: row.get(1)?,
                created_at: row.get(2)?,
                updated_at: row.get(3)?,
            })
        })?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(DatabaseError::from)
    }

    pub fn rename_conversation(&self, id: i64, title: &str) -> Result<bool, DatabaseError> {
        let title = title.trim();

        if title.is_empty() {
            return Ok(false);
        }

        let changed = self.connection.execute(
            "
            UPDATE conversations
            SET title = ?1, updated_at = ?2
            WHERE id = ?3
            ",
            params![title, timestamp(), id],
        )?;

        Ok(changed > 0)
    }

    pub fn delete_conversation(&self, id: i64) -> Result<bool, DatabaseError> {
        let deleted = self
            .connection
            .execute("DELETE FROM conversations WHERE id = ?1", [id])?;

        Ok(deleted > 0)
    }

    pub fn save_message(
        &self,
        conversation_id: i64,
        role: &str,
        content: &str,
    ) -> Result<ConversationMessage, DatabaseError> {
        self.save_message_with_metadata(conversation_id, role, content, None, None)
    }

    pub fn save_message_with_metadata(
        &self,
        conversation_id: i64,
        role: &str,
        content: &str,
        tool_calls_json: Option<&str>,
        tool_name: Option<&str>,
    ) -> Result<ConversationMessage, DatabaseError> {
        if !matches!(role, "system" | "user" | "assistant" | "tool") {
            return Err(DatabaseError::InvalidMessageRole(role.to_string()));
        }

        let now = timestamp();

        let transaction = self.connection.unchecked_transaction()?;

        transaction.execute(
            "
        INSERT INTO messages (
            conversation_id,
            role,
            content,
            created_at,
            tool_calls_json,
            tool_name
        )
        VALUES (?1, ?2, ?3, ?4, ?5, ?6)
        ",
            params![
                conversation_id,
                role,
                content,
                now,
                tool_calls_json,
                tool_name
            ],
        )?;

        let message_id = transaction.last_insert_rowid();

        // Every non-system conversation message becomes a context item.
        if role != "system" {
            transaction.execute(
                "
        INSERT INTO context_items (
            conversation_id,
            message_id,
            priority,
            created_at,
            updated_at
        )
        VALUES (?1, ?2, 'medium', ?3, ?3)
        ",
                params![conversation_id, message_id, now],
            )?;
        }

        let generated_title: String = content
            .lines()
            .next()
            .unwrap_or("")
            .trim()
            .chars()
            .take(80)
            .collect();

        transaction.execute(
            "
        UPDATE conversations
        SET
            title = CASE
                WHEN title = 'New Chat'
                    AND ?1 = 'user'
                    AND ?2 != ''
                THEN ?2
                ELSE title
            END,
            updated_at = ?3
        WHERE id = ?4
        ",
            params![role, generated_title, now, conversation_id],
        )?;

        let message = transaction.query_row(
            "
        SELECT
            id,
            conversation_id,
            role,
            content,
            created_at,
            tool_calls_json,
            tool_name
        FROM messages
        WHERE id = ?1
        ",
            [message_id],
            |row| {
                Ok(ConversationMessage {
                    id: row.get(0)?,
                    conversation_id: row.get(1)?,
                    role: row.get(2)?,
                    content: row.get(3)?,
                    created_at: row.get(4)?,
                    tool_calls_json: row.get(5)?,
                    tool_name: row.get(6)?,
                })
            },
        )?;

        transaction.commit()?;

        Ok(message)
    }

    pub fn list_messages(
        &self,
        conversation_id: i64,
    ) -> Result<Vec<ConversationMessage>, DatabaseError> {
        let mut statement = self.connection.prepare(
            "
    SELECT
        id,
        conversation_id,
        role,
        content,
        created_at,
        tool_calls_json,
        tool_name
    FROM messages
    WHERE conversation_id = ?1
    ORDER BY id ASC
    ",
        )?;

        let rows = statement.query_map([conversation_id], |row| {
            Ok(ConversationMessage {
                id: row.get(0)?,
                conversation_id: row.get(1)?,
                role: row.get(2)?,
                content: row.get(3)?,
                created_at: row.get(4)?,
                tool_calls_json: row.get(5)?,
                tool_name: row.get(6)?,
            })
        })?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(DatabaseError::from)
    }

    pub fn search_conversations(&self, query: &str) -> Result<Vec<Conversation>, DatabaseError> {
        if query.trim().is_empty() {
            return self.list_conversations();
        }

        let mut statement = self.connection.prepare(
            "
            SELECT DISTINCT
                c.id,
                c.title,
                c.created_at,
                c.updated_at
            FROM conversations c
            LEFT JOIN messages m
                ON m.conversation_id = c.id
            WHERE
                instr(lower(c.title), lower(?1)) > 0
                OR instr(lower(m.content), lower(?1)) > 0
            ORDER BY c.updated_at DESC, c.id DESC
            ",
        )?;

        let rows = statement.query_map([query.trim()], |row| {
            Ok(Conversation {
                id: row.get(0)?,
                title: row.get(1)?,
                created_at: row.get(2)?,
                updated_at: row.get(3)?,
            })
        })?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(DatabaseError::from)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Database;

    #[test]
    fn creates_and_lists_conversations() {
        let database = Database::open(":memory:").unwrap();

        let conversation = database.create_conversation(Some("Development")).unwrap();

        let conversations = database.list_conversations().unwrap();

        assert_eq!(conversations.len(), 1);
        assert_eq!(conversations[0].id, conversation.id);
        assert_eq!(conversations[0].title, "Development");
    }

    #[test]
    fn saves_and_retrieves_messages_in_order() {
        let database = Database::open(":memory:").unwrap();

        let conversation = database.create_conversation(None).unwrap();

        let first = database
            .save_message(conversation.id, "user", "Hello")
            .unwrap();

        let second = database
            .save_message(conversation.id, "assistant", "Hello there")
            .unwrap();

        let messages = database.list_messages(conversation.id).unwrap();

        assert_eq!(messages.len(), 2);
        assert_eq!(messages[0].id, first.id);
        assert_eq!(messages[1].id, second.id);
        assert_eq!(messages[0].content, "Hello");
        assert_eq!(messages[1].content, "Hello there");
    }

    #[test]
    fn automatically_generates_conversation_title() {
        let database = Database::open(":memory:").unwrap();

        let conversation = database.create_conversation(None).unwrap();

        database
            .save_message(conversation.id, "user", "Help me build a Rust application")
            .unwrap();

        let updated = database.get_conversation(conversation.id).unwrap().unwrap();

        assert_eq!(updated.title, "Help me build a Rust application");
    }

    #[test]
    fn supports_conversation_renaming() {
        let database = Database::open(":memory:").unwrap();

        let conversation = database.create_conversation(None).unwrap();

        assert!(
            database
                .rename_conversation(conversation.id, "New Title")
                .unwrap()
        );

        let updated = database.get_conversation(conversation.id).unwrap().unwrap();

        assert_eq!(updated.title, "New Title");
    }

    #[test]
    fn deleting_conversation_deletes_its_messages() {
        let database = Database::open(":memory:").unwrap();

        let conversation = database.create_conversation(None).unwrap();

        database
            .save_message(conversation.id, "user", "Test")
            .unwrap();

        assert!(database.delete_conversation(conversation.id).unwrap());

        assert!(
            database
                .get_conversation(conversation.id)
                .unwrap()
                .is_none()
        );

        assert!(database.list_messages(conversation.id).unwrap().is_empty());
    }

    #[test]
    fn searches_conversation_titles_and_messages() {
        let database = Database::open(":memory:").unwrap();

        let first = database
            .create_conversation(Some("Rust development"))
            .unwrap();

        let second = database
            .create_conversation(Some("Other conversation"))
            .unwrap();

        database
            .save_message(second.id, "user", "Working on SQLite")
            .unwrap();

        assert_eq!(database.search_conversations("rust").unwrap().len(), 1);

        assert_eq!(database.search_conversations("sqlite").unwrap().len(), 1);

        assert_eq!(database.search_conversations("").unwrap().len(), 2);

        assert!(database.get_conversation(first.id).unwrap().is_some());
    }

    #[test]
    fn rejects_invalid_message_roles() {
        let database = Database::open(":memory:").unwrap();

        let conversation = database.create_conversation(None).unwrap();

        let result = database.save_message(conversation.id, "invalid", "Test");

        assert!(matches!(result, Err(DatabaseError::InvalidMessageRole(_))));
    }

    #[test]
    fn preserves_messages_after_database_reopen() {
        let directory = std::env::temp_dir().join(format!(
            "evolveai-conversation-test-{}-{}",
            std::process::id(),
            timestamp()
        ));

        std::fs::create_dir_all(&directory).unwrap();

        let path = directory.join("test.db");

        let conversation_id;

        {
            let database = Database::open(&path).unwrap();

            let conversation = database
                .create_conversation(Some("Persistent Chat"))
                .unwrap();

            conversation_id = conversation.id;

            database
                .save_message(conversation.id, "user", "Remember this conversation")
                .unwrap();
        }

        {
            let database = Database::open(&path).unwrap();

            let conversation = database.get_conversation(conversation_id).unwrap().unwrap();

            let messages = database.list_messages(conversation_id).unwrap();

            assert_eq!(conversation.title, "Persistent Chat");
            assert_eq!(messages.len(), 1);
            assert_eq!(messages[0].content, "Remember this conversation");
        }

        let _ = std::fs::remove_dir_all(directory);
    }
}
