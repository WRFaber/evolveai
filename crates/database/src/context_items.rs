use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{OptionalExtension, params};
use serde::{Deserialize, Serialize};

use crate::{Database, DatabaseError};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum ContextPriority {
    High,
    Medium,
    Low,
    Exclude,
}

impl ContextPriority {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::High => "high",
            Self::Medium => "medium",
            Self::Low => "low",
            Self::Exclude => "exclude",
        }
    }
}

impl TryFrom<&str> for ContextPriority {
    type Error = String;

    fn try_from(value: &str) -> Result<Self, Self::Error> {
        match value {
            "high" => Ok(Self::High),
            "medium" => Ok(Self::Medium),
            "low" => Ok(Self::Low),
            "exclude" => Ok(Self::Exclude),
            _ => Err(format!("Invalid context priority: {value}")),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct ContextItem {
    pub id: i64,
    pub conversation_id: i64,
    pub message_id: i64,
    pub role: String,
    pub content: String,
    pub tool_calls_json: Option<String>,
    pub tool_name: Option<String>,
    pub priority: ContextPriority,
    pub created_at: i64,
    pub updated_at: i64,
}

fn timestamp() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs()
        .min(i64::MAX as u64) as i64
}

impl Database {
    pub fn list_context_items(
        &self,
        conversation_id: i64,
    ) -> Result<Vec<ContextItem>, DatabaseError> {
        let mut statement = self.connection.prepare(
            "
            SELECT
                ci.id,
                ci.conversation_id,
                ci.message_id,
                m.role,
                m.content,
                m.tool_calls_json,
                m.tool_name,
                ci.priority,
                ci.created_at,
                ci.updated_at
            FROM context_items ci
            INNER JOIN messages m ON m.id = ci.message_id
            WHERE ci.conversation_id = ?1
            ORDER BY ci.id ASC
            ",
        )?;

        let rows = statement.query_map([conversation_id], |row| {
            let priority: String = row.get(7)?;

            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, i64>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
                row.get::<_, Option<String>>(5)?,
                row.get::<_, Option<String>>(6)?,
                priority,
                row.get::<_, i64>(8)?,
                row.get::<_, i64>(9)?,
            ))
        })?;

        let mut items = Vec::new();

        for row in rows {
            let (
                id,
                conversation_id,
                message_id,
                role,
                content,
                tool_calls_json,
                tool_name,
                priority,
                created_at,
                updated_at,
            ) = row?;

            let priority = ContextPriority::try_from(priority.as_str())
                .map_err(|_| DatabaseError::InvalidContextPriority(priority))?;

            items.push(ContextItem {
                id,
                conversation_id,
                message_id,
                role,
                content,
                tool_calls_json,
                tool_name,
                priority,
                created_at,
                updated_at,
            });
        }

        Ok(items)
    }

    pub fn get_context_item(&self, item_id: i64) -> Result<Option<ContextItem>, DatabaseError> {
        let mut statement = self.connection.prepare(
            "
            SELECT
                ci.id,
                ci.conversation_id,
                ci.message_id,
                m.role,
                m.content,
                m.tool_calls_json,
                m.tool_name,
                ci.priority,
                ci.created_at,
                ci.updated_at
            FROM context_items ci
            INNER JOIN messages m ON m.id = ci.message_id
            WHERE ci.id = ?1
            ",
        )?;

        let item = statement
            .query_row([item_id], |row| {
                let priority: String = row.get(7)?;

                Ok((
                    row.get::<_, i64>(0)?,
                    row.get::<_, i64>(1)?,
                    row.get::<_, i64>(2)?,
                    row.get::<_, String>(3)?,
                    row.get::<_, String>(4)?,
                    row.get::<_, Option<String>>(5)?,
                    row.get::<_, Option<String>>(6)?,
                    priority,
                    row.get::<_, i64>(8)?,
                    row.get::<_, i64>(9)?,
                ))
            })
            .optional()?;

        item.map(
            |(
                id,
                conversation_id,
                message_id,
                role,
                content,
                tool_calls_json,
                tool_name,
                priority,
                created_at,
                updated_at,
            )| {
                Ok(ContextItem {
                    id,
                    conversation_id,
                    message_id,
                    role,
                    content,
                    tool_calls_json,
                    tool_name,
                    priority: ContextPriority::try_from(priority.as_str())
                        .map_err(DatabaseError::InvalidContextPriority)?,
                    created_at,
                    updated_at,
                })
            },
        )
        .transpose()
    }

    pub fn update_context_item_priority(
        &self,
        conversation_id: i64,
        item_id: i64,
        priority: ContextPriority,
    ) -> Result<bool, DatabaseError> {
        let changed = self.connection.execute(
            "
            UPDATE context_items
            SET priority = ?1, updated_at = ?2
            WHERE id = ?3 AND conversation_id = ?4
            ",
            params![priority.as_str(), timestamp(), item_id, conversation_id],
        )?;

        Ok(changed > 0)
    }

    pub fn context_item_count(&self, conversation_id: i64) -> Result<usize, DatabaseError> {
        let count: i64 = self.connection.query_row(
            "
            SELECT COUNT(*)
            FROM context_items
            WHERE conversation_id = ?1
            ",
            [conversation_id],
            |row| row.get(0),
        )?;

        Ok(count as usize)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn automatically_creates_context_items_for_messages() {
        let database = Database::open(":memory:").unwrap();
        let conversation = database.create_conversation(None).unwrap();

        database
            .save_message(conversation.id, "user", "Hello")
            .unwrap();

        database
            .save_message(conversation.id, "assistant", "Hello there")
            .unwrap();

        let items = database.list_context_items(conversation.id).unwrap();

        assert_eq!(items.len(), 2);
        assert_eq!(items[0].priority, ContextPriority::Medium);
        assert_eq!(items[1].priority, ContextPriority::Medium);
    }

    #[test]
    fn updates_context_item_priority() {
        let database = Database::open(":memory:").unwrap();
        let conversation = database.create_conversation(None).unwrap();

        let message = database
            .save_message(conversation.id, "user", "Important information")
            .unwrap();

        let item = database
            .list_context_items(conversation.id)
            .unwrap()
            .remove(0);

        assert_eq!(item.message_id, message.id);

        assert!(
            database
                .update_context_item_priority(conversation.id, item.id, ContextPriority::High,)
                .unwrap()
        );

        let updated = database.get_context_item(item.id).unwrap().unwrap();

        assert_eq!(updated.priority, ContextPriority::High);
    }

    #[test]
    fn excludes_items_without_deleting_original_messages() {
        let database = Database::open(":memory:").unwrap();
        let conversation = database.create_conversation(None).unwrap();

        let message = database
            .save_message(conversation.id, "user", "Keep this in history")
            .unwrap();

        let item = database
            .list_context_items(conversation.id)
            .unwrap()
            .remove(0);

        database
            .update_context_item_priority(conversation.id, item.id, ContextPriority::Exclude)
            .unwrap();

        let items = database.list_context_items(conversation.id).unwrap();

        assert_eq!(items[0].priority, ContextPriority::Exclude);

        let messages = database.list_messages(conversation.id).unwrap();

        assert_eq!(messages.len(), 1);
        assert_eq!(messages[0].id, message.id);
    }

    #[test]
    fn system_messages_do_not_become_context_items() {
        let database = Database::open(":memory:").unwrap();
        let conversation = database.create_conversation(None).unwrap();

        database
            .save_message(conversation.id, "system", "System instructions")
            .unwrap();

        assert!(
            database
                .list_context_items(conversation.id)
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn rejects_priority_update_for_another_conversation() {
        let database = Database::open(":memory:").unwrap();

        let first = database.create_conversation(None).unwrap();
        let second = database.create_conversation(None).unwrap();

        database.save_message(first.id, "user", "First").unwrap();

        let item = database.list_context_items(first.id).unwrap().remove(0);

        let changed = database
            .update_context_item_priority(second.id, item.id, ContextPriority::High)
            .unwrap();

        assert!(!changed);
    }
}
