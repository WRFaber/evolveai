use evolveai_llm::LlmMessage;

use crate::DatabaseError;

/// Serialize LLM messages into a persistent JSON snapshot.
pub fn serialize_context(messages: &[LlmMessage]) -> Result<String, DatabaseError> {
    Ok(serde_json::to_string(messages)?)
}

/// Reconstruct LLM messages from a persistent JSON snapshot.
pub fn deserialize_context(content: &str) -> Result<Vec<LlmMessage>, DatabaseError> {
    Ok(serde_json::from_str(content)?)
}

#[cfg(test)]
mod tests {
    use super::*;
    use evolveai_llm::LlmMessage;

    #[test]
    fn serializes_and_deserializes_context() {
        let messages = vec![
            LlmMessage {
                role: "user".into(),
                content: "Hello".into(),
                tool_calls: Vec::new(),
                tool_name: None,
            },
            LlmMessage {
                role: "assistant".into(),
                content: "Hello there".into(),
                tool_calls: Vec::new(),
                tool_name: None,
            },
        ];

        let serialized = serialize_context(&messages).unwrap();
        let restored = deserialize_context(&serialized).unwrap();

        assert_eq!(restored.len(), 2);
        assert_eq!(restored[0].role, "user");
        assert_eq!(restored[0].content, "Hello");
        assert_eq!(restored[1].role, "assistant");
        assert_eq!(restored[1].content, "Hello there");
    }

    #[test]
    fn rejects_invalid_context_json() {
        let result = deserialize_context("not valid json");

        assert!(result.is_err());
    }
}
