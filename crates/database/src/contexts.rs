use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::OptionalExtension;
use serde::{Deserialize, Serialize};

use crate::{Database, DatabaseError};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ConversationContext {
    pub id: i64,
    pub conversation_id: i64,
    pub version: i64,
    pub content: String,
    pub estimated_tokens: usize,
    pub created_at: i64,
    pub is_active: bool,
}

fn timestamp() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        .min(i64::MAX as u64) as i64
}

impl Database {
    pub fn save_context(
        &self,
        conversation_id: i64,
        content: &str,
        estimated_tokens: usize,
    ) -> Result<ConversationContext, DatabaseError> {
        let transaction = self.connection.unchecked_transaction()?;

        let next_version: i64 = transaction.query_row(
            "
            SELECT COALESCE(MAX(version), 0) + 1
            FROM conversation_contexts
            WHERE conversation_id = ?1
            ",
            [conversation_id],
            |row| row.get(0),
        )?;

        let now = timestamp();

        transaction.execute(
            "
            UPDATE conversation_contexts
            SET is_active = 0
            WHERE conversation_id = ?1
            ",
            [conversation_id],
        )?;

        transaction.execute(
            "
            INSERT INTO conversation_contexts (
                conversation_id,
                version,
                content,
                estimated_tokens,
                created_at,
                is_active
            )
            VALUES (?1, ?2, ?3, ?4, ?5, 1)
            ",
            rusqlite::params![
                conversation_id,
                next_version,
                content,
                estimated_tokens as i64,
                now
            ],
        )?;

        let id = transaction.last_insert_rowid();

        let context = transaction.query_row(
            "
            SELECT id, conversation_id, version, content,
                   estimated_tokens, created_at, is_active
            FROM conversation_contexts
            WHERE id = ?1
            ",
            [id],
            |row| {
                Ok(ConversationContext {
                    id: row.get(0)?,
                    conversation_id: row.get(1)?,
                    version: row.get(2)?,
                    content: row.get(3)?,
                    estimated_tokens: row.get::<_, i64>(4)? as usize,
                    created_at: row.get(5)?,
                    is_active: row.get::<_, i64>(6)? != 0,
                })
            },
        )?;

        transaction.commit()?;

        Ok(context)
    }

    pub fn get_context_by_id(&self, id: i64) -> Result<Option<ConversationContext>, DatabaseError> {
        self.connection
            .query_row(
                "
            SELECT id, conversation_id, version, content,
                   estimated_tokens, created_at, is_active
            FROM conversation_contexts
            WHERE id = ?1
            ",
                [id],
                |row| {
                    Ok(ConversationContext {
                        id: row.get(0)?,
                        conversation_id: row.get(1)?,
                        version: row.get(2)?,
                        content: row.get(3)?,
                        estimated_tokens: row.get::<_, i64>(4)? as usize,
                        created_at: row.get(5)?,
                        is_active: row.get::<_, i64>(6)? != 0,
                    })
                },
            )
            .optional()
            .map_err(DatabaseError::from)
    }

    pub fn get_active_context(
        &self,
        conversation_id: i64,
    ) -> Result<Option<ConversationContext>, DatabaseError> {
        self.connection
            .query_row(
                "
                SELECT id, conversation_id, version, content,
                       estimated_tokens, created_at, is_active
                FROM conversation_contexts
                WHERE conversation_id = ?1
                  AND is_active = 1
                ",
                [conversation_id],
                |row| {
                    Ok(ConversationContext {
                        id: row.get(0)?,
                        conversation_id: row.get(1)?,
                        version: row.get(2)?,
                        content: row.get(3)?,
                        estimated_tokens: row.get::<_, i64>(4)? as usize,
                        created_at: row.get(5)?,
                        is_active: row.get::<_, i64>(6)? != 0,
                    })
                },
            )
            .optional()
            .map_err(DatabaseError::from)
    }

    pub fn list_context_versions(
        &self,
        conversation_id: i64,
    ) -> Result<Vec<ConversationContext>, DatabaseError> {
        let mut statement = self.connection.prepare(
            "
            SELECT id, conversation_id, version, content,
                   estimated_tokens, created_at, is_active
            FROM conversation_contexts
            WHERE conversation_id = ?1
            ORDER BY version DESC
            ",
        )?;

        let rows = statement.query_map([conversation_id], |row| {
            Ok(ConversationContext {
                id: row.get(0)?,
                conversation_id: row.get(1)?,
                version: row.get(2)?,
                content: row.get(3)?,
                estimated_tokens: row.get::<_, i64>(4)? as usize,
                created_at: row.get(5)?,
                is_active: row.get::<_, i64>(6)? != 0,
            })
        })?;

        rows.collect::<Result<Vec<_>, _>>()
            .map_err(DatabaseError::from)
    }

    pub fn activate_context(
        &self,
        conversation_id: i64,
        version: i64,
    ) -> Result<bool, DatabaseError> {
        let transaction = self.connection.unchecked_transaction()?;

        let exists: bool = transaction.query_row(
            "
            SELECT EXISTS (
                SELECT 1
                FROM conversation_contexts
                WHERE conversation_id = ?1
                  AND version = ?2
            )
            ",
            rusqlite::params![conversation_id, version],
            |row| row.get(0),
        )?;

        if !exists {
            transaction.rollback()?;
            return Ok(false);
        }

        transaction.execute(
            "
            UPDATE conversation_contexts
            SET is_active = 0
            WHERE conversation_id = ?1
            ",
            [conversation_id],
        )?;

        transaction.execute(
            "
            UPDATE conversation_contexts
            SET is_active = 1
            WHERE conversation_id = ?1
              AND version = ?2
            ",
            rusqlite::params![conversation_id, version],
        )?;

        transaction.commit()?;

        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Database;

    #[test]
    fn saves_and_retrieves_active_context() {
        let database = Database::open(":memory:").unwrap();
        let conversation = database.create_conversation(None).unwrap();

        let context = database
            .save_context(conversation.id, "Initial context", 100)
            .unwrap();

        assert_eq!(context.version, 1);
        assert!(context.is_active);

        let active = database
            .get_active_context(conversation.id)
            .unwrap()
            .unwrap();

        assert_eq!(active.content, "Initial context");
        assert_eq!(active.version, 1);
    }

    #[test]
    fn creates_new_versions_without_deleting_previous_contexts() {
        let database = Database::open(":memory:").unwrap();
        let conversation = database.create_conversation(None).unwrap();

        database
            .save_context(conversation.id, "Version one", 100)
            .unwrap();

        database
            .save_context(conversation.id, "Version two", 200)
            .unwrap();

        let versions = database.list_context_versions(conversation.id).unwrap();

        assert_eq!(versions.len(), 2);
        assert_eq!(versions[0].version, 2);
        assert_eq!(versions[0].content, "Version two");
        assert!(versions[0].is_active);

        assert_eq!(versions[1].version, 1);
        assert_eq!(versions[1].content, "Version one");
        assert!(!versions[1].is_active);
    }

    #[test]
    fn restores_previous_context_version() {
        let database = Database::open(":memory:").unwrap();
        let conversation = database.create_conversation(None).unwrap();

        database
            .save_context(conversation.id, "Version one", 100)
            .unwrap();

        database
            .save_context(conversation.id, "Version two", 200)
            .unwrap();

        assert!(database.activate_context(conversation.id, 1).unwrap());

        let active = database
            .get_active_context(conversation.id)
            .unwrap()
            .unwrap();

        assert_eq!(active.version, 1);
        assert_eq!(active.content, "Version one");
    }

    #[test]
    fn rejects_activation_of_nonexistent_context() {
        let database = Database::open(":memory:").unwrap();
        let conversation = database.create_conversation(None).unwrap();

        assert!(!database.activate_context(conversation.id, 99).unwrap());
    }

    #[test]
    fn conversations_have_independent_context_versions() {
        let database = Database::open(":memory:").unwrap();

        let first = database.create_conversation(None).unwrap();
        let second = database.create_conversation(None).unwrap();

        database
            .save_context(first.id, "First conversation", 100)
            .unwrap();

        let second_context = database
            .save_context(second.id, "Second conversation", 200)
            .unwrap();

        assert_eq!(second_context.version, 1);

        assert!(database.get_active_context(first.id).unwrap().is_some());

        assert!(database.get_active_context(second.id).unwrap().is_some());
    }

    #[test]
    fn preserves_context_snapshots_after_database_reopen() {
        let directory = std::env::temp_dir().join(format!(
            "evolveai-context-persistence-{}-{}",
            std::process::id(),
            timestamp()
        ));

        std::fs::create_dir_all(&directory).unwrap();

        let path = directory.join("test.db");
        let conversation_id;
        let context_id;

        {
            let database = Database::open(&path).unwrap();

            let conversation = database.create_conversation(None).unwrap();
            conversation_id = conversation.id;

            let context = database
                .save_context(conversation.id, "Persistent context", 500)
                .unwrap();

            context_id = context.id;
        }

        {
            let database = Database::open(&path).unwrap();

            let context = database.get_context_by_id(context_id).unwrap().unwrap();

            assert_eq!(context.conversation_id, conversation_id);
            assert_eq!(context.version, 1);
            assert_eq!(context.content, "Persistent context");
            assert_eq!(context.estimated_tokens, 500);
            assert!(context.is_active);

            let active = database
                .get_active_context(conversation_id)
                .unwrap()
                .unwrap();

            assert_eq!(active.id, context_id);
        }

        let _ = std::fs::remove_dir_all(directory);
    }

    #[test]
    fn deleting_conversation_deletes_context_snapshots() {
        let database = Database::open(":memory:").unwrap();

        let conversation = database.create_conversation(None).unwrap();

        database
            .save_context(conversation.id, "Context one", 100)
            .unwrap();

        database
            .save_context(conversation.id, "Context two", 200)
            .unwrap();

        assert_eq!(
            database
                .list_context_versions(conversation.id)
                .unwrap()
                .len(),
            2
        );

        assert!(database.delete_conversation(conversation.id).unwrap());

        assert!(
            database
                .list_context_versions(conversation.id)
                .unwrap()
                .is_empty()
        );
    }
}
