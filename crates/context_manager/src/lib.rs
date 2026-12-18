use evolveai_llm::LlmMessage;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ContextConfig {
    pub max_tokens: usize,
    pub reserved_output_tokens: usize,
    pub min_recent_messages: usize,
}

impl Default for ContextConfig {
    fn default() -> Self {
        Self {
            max_tokens: 8192,
            reserved_output_tokens: 2048,
            min_recent_messages: 4,
        }
    }
}

#[derive(Debug, Clone)]
pub struct ContextManager {
    config: ContextConfig,
}

#[derive(Debug, Clone)]
pub struct ContextResult {
    pub messages: Vec<LlmMessage>,
    pub estimated_tokens: usize,
    pub removed_messages: usize,
    pub available_tokens: usize,
    pub max_tokens: usize,
    pub reserved_output_tokens: usize,
    pub utilization_percent: f32,
    pub context_is_truncated: bool,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessagePriority {
    High,
    Medium,
    Low,
    Exclude,
}

#[derive(Debug, Clone)]
pub struct PrioritizedMessage {
    pub message: LlmMessage,
    pub priority: MessagePriority,
}

#[derive(Default)]
struct PriorityGroup {
    messages: Vec<LlmMessage>,
    tokens: usize,
    excluded: bool,
    rank: u8,
}

impl PriorityGroup {
    fn push(&mut self, item: &PrioritizedMessage) {
        self.tokens += ContextManager::estimate_message_tokens(&item.message);
        self.messages.push(item.message.clone());

        let rank = match item.priority {
            MessagePriority::High => 3,
            MessagePriority::Medium => 2,
            MessagePriority::Low => 1,
            MessagePriority::Exclude => {
                self.excluded = true;
                0
            }
        };
        self.rank = self.rank.max(rank);
    }
}
impl ContextManager {
    pub fn new(config: ContextConfig) -> Self {
        Self { config }
    }

    pub fn estimate_tokens(text: &str) -> usize {
        text.split_whitespace().count().max(1) * 4 / 3
    }

    pub fn estimate_message_tokens(message: &LlmMessage) -> usize {
        let mut tokens = Self::estimate_tokens(&message.content) + 4;

        for call in &message.tool_calls {
            tokens += Self::estimate_tokens(&call.name);
            tokens += Self::estimate_tokens(&call.arguments.to_string());
        }

        if let Some(name) = &message.tool_name {
            tokens += Self::estimate_tokens(name);
        }

        tokens
    }

    pub fn available_tokens(&self) -> usize {
        self.config
            .max_tokens
            .saturating_sub(self.config.reserved_output_tokens)
    }

    pub fn prepare_context(&self, messages: &[LlmMessage]) -> Result<ContextResult, String> {
        let budget = self.available_tokens();

        if budget == 0 {
            return Err("Context input budget is zero.".into());
        }

        let system_messages: Vec<LlmMessage> = messages
            .iter()
            .filter(|message| message.role == "system")
            .cloned()
            .collect();

        let conversation_messages: Vec<LlmMessage> = messages
            .iter()
            .filter(|message| message.role != "system")
            .cloned()
            .collect();

        let system_tokens: usize = system_messages
            .iter()
            .map(Self::estimate_message_tokens)
            .sum();

        if system_tokens >= budget {
            return Err("System instructions exceed the available context budget.".into());
        }

        let mut used_tokens = system_tokens;

        let groups = Self::message_groups(&conversation_messages);

        // Select the newest contiguous sequence of complete message groups.
        let mut selected = Vec::new();

        for group in groups.iter().rev() {
            let group_tokens: usize = group.iter().map(Self::estimate_message_tokens).sum();

            if used_tokens + group_tokens > budget {
                break;
            }

            used_tokens += group_tokens;
            selected.push(group.clone());
        }

        selected.reverse();

        let mut result_messages = system_messages;

        for group in selected {
            result_messages.extend(group);
        }

        let removed_messages = messages.len().saturating_sub(result_messages.len());

        let estimated_tokens = result_messages
            .iter()
            .map(Self::estimate_message_tokens)
            .sum();

        let utilization_percent =
            (estimated_tokens as f64 / budget as f64 * 100.0).min(100.0) as f32;

        Ok(ContextResult {
            context_is_truncated: removed_messages > 0,
            messages: result_messages,
            estimated_tokens,
            removed_messages,
            available_tokens: budget,
            max_tokens: self.config.max_tokens,
            reserved_output_tokens: self.config.reserved_output_tokens,
            utilization_percent,
        })
    }

    /// Priority-aware context selection. `items` must be in chronological order.
    pub fn prepare_context_with_priorities(
        &self,
        items: &[PrioritizedMessage],
    ) -> Result<ContextResult, String> {
        let budget = self.available_tokens();

        if budget == 0 {
            return Err("Context input budget is zero.".into());
        }

        let system_messages: Vec<LlmMessage> = items
            .iter()
            .filter(|item| item.message.role == "system")
            .map(|item| item.message.clone())
            .collect();

        let system_tokens: usize = system_messages
            .iter()
            .map(Self::estimate_message_tokens)
            .sum();

        if system_tokens >= budget {
            return Err("System instructions exceed the available context budget.".into());
        }

        // Build complete groups so tool calls and responses are never split.
        let mut groups: Vec<PriorityGroup> = Vec::new();
        let mut current = PriorityGroup::default();
        let mut non_system_total = 0usize;

        for item in items.iter().filter(|item| item.message.role != "system") {
            non_system_total += 1;
            current.push(item);

            if item.message.role != "assistant" || item.message.tool_calls.is_empty() {
                groups.push(std::mem::take(&mut current));
            }
        }

        if !current.messages.is_empty() {
            groups.push(current);
        }

        let mut selected = vec![false; groups.len()];
        let mut used_tokens = system_tokens;

        // The latest group (the message being answered) is always included.
        if let Some(last) = groups.len().checked_sub(1) {
            used_tokens += groups[last].tokens;

            if used_tokens > budget {
                return Err("The latest message exceeds the available context budget.".into());
            }

            selected[last] = true;
        }

        // Fill remaining budget: High, then Medium, then Low; newest first.
        for rank in [3u8, 2, 1] {
            for index in (0..groups.len()).rev() {
                let group = &groups[index];

                if selected[index] || group.excluded || group.rank != rank {
                    continue;
                }

                if used_tokens + group.tokens > budget {
                    continue;
                }

                used_tokens += group.tokens;
                selected[index] = true;
            }
        }

        let mut result_messages = system_messages;
        let mut included = 0usize;

        for (index, group) in groups.iter().enumerate() {
            if selected[index] {
                included += group.messages.len();
                result_messages.extend(group.messages.iter().cloned());
            }
        }

        let removed_messages = non_system_total - included;

        let estimated_tokens: usize = result_messages
            .iter()
            .map(Self::estimate_message_tokens)
            .sum();

        let utilization_percent =
            (estimated_tokens as f64 / budget as f64 * 100.0).min(100.0) as f32;

        Ok(ContextResult {
            context_is_truncated: removed_messages > 0,
            messages: result_messages,
            estimated_tokens,
            removed_messages,
            available_tokens: budget,
            max_tokens: self.config.max_tokens,
            reserved_output_tokens: self.config.reserved_output_tokens,
            utilization_percent,
        })
    }

    fn message_groups(messages: &[LlmMessage]) -> Vec<Vec<LlmMessage>> {
        let mut groups = Vec::new();
        let mut current = Vec::new();

        for message in messages {
            current.push(message.clone());

            if message.role != "assistant" || message.tool_calls.is_empty() {
                groups.push(std::mem::take(&mut current));
            }
        }

        if !current.is_empty() {
            groups.push(current);
        }

        groups
    }

    pub fn config(&self) -> &ContextConfig {
        &self.config
    }
}

impl Default for ContextManager {
    fn default() -> Self {
        Self::new(ContextConfig::default())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn message(role: &str, content: &str) -> LlmMessage {
        LlmMessage {
            role: role.to_string(),
            content: content.to_string(),
            tool_calls: Vec::new(),
            tool_name: None,
        }
    }

    fn manager(max_tokens: usize, reserved_output_tokens: usize) -> ContextManager {
        ContextManager::new(ContextConfig {
            max_tokens,
            reserved_output_tokens,
            min_recent_messages: 4,
        })
    }

    #[test]
    fn reports_context_accounting() {
        let manager = manager(1000, 200);

        let messages = vec![
            message("user", "Hello"),
            message("assistant", "Hello there"),
        ];

        let result = manager.prepare_context(&messages).unwrap();

        assert_eq!(result.max_tokens, 1000);
        assert_eq!(result.reserved_output_tokens, 200);
        assert_eq!(result.available_tokens, 800);
        assert_eq!(result.removed_messages, 0);
        assert!(!result.context_is_truncated);
        assert!(result.utilization_percent > 0.0);
    }

    #[test]
    fn reports_truncated_context() {
        let manager = manager(30, 10);

        let messages = vec![
            message("user", "one two three four five six seven eight nine ten"),
            message(
                "assistant",
                "one two three four five six seven eight nine ten",
            ),
            message("user", "one two three four five six seven eight nine ten"),
            message(
                "assistant",
                "one two three four five six seven eight nine ten",
            ),
        ];

        let result = manager.prepare_context(&messages).unwrap();

        assert!(result.context_is_truncated);
        assert!(result.removed_messages > 0);
        assert!(result.estimated_tokens <= result.available_tokens);
    }

    #[test]
    fn preserves_system_messages() {
        let manager = manager(1000, 200);

        let messages = vec![
            message("system", "You are EvolveAI."),
            message("user", "Hello"),
        ];

        let result = manager.prepare_context(&messages).unwrap();

        assert_eq!(result.messages[0].role, "system");
        assert_eq!(result.messages.len(), 2);
    }

    #[test]
    fn preserves_tool_call_groups() {
        let manager = manager(1000, 200);

        let mut assistant = message("assistant", "");

        assistant.tool_calls.push(evolveai_llm::LlmToolCall {
            name: "test_tool".to_string(),
            arguments: json!({ "value": 1 }),
        });

        let messages = vec![
            message("user", "Run the tool"),
            assistant,
            LlmMessage {
                role: "tool".to_string(),
                content: "{\"result\":\"success\"}".to_string(),
                tool_calls: Vec::new(),
                tool_name: Some("test_tool".to_string()),
            },
            message("assistant", "The tool succeeded"),
        ];

        let result = manager.prepare_context(&messages).unwrap();

        assert_eq!(result.messages.len(), 4);
        assert_eq!(result.messages[1].role, "assistant");
        assert_eq!(result.messages[2].role, "tool");
    }

    #[test]
    fn selects_newest_contiguous_messages() {
        let manager = manager(20, 5);

        let messages = vec![
            message("user", "one two three four five six seven eight nine ten"),
            message(
                "assistant",
                "one two three four five six seven eight nine ten",
            ),
            message("user", "recent"),
        ];

        let result = manager.prepare_context(&messages).unwrap();

        assert_eq!(result.messages.len(), 1);
        assert_eq!(result.messages[0].content, "recent");
        assert!(result.context_is_truncated);
    }

    #[test]
    fn rejects_zero_input_budget() {
        let manager = manager(100, 100);

        let result = manager.prepare_context(&[message("user", "Hello")]);

        assert!(result.is_err());
    }

    // Each labeled message is 30 words = 44 estimated tokens.
    fn labeled(label: &str) -> String {
        format!("{label} {}", "w ".repeat(29).trim_end())
    }

    fn item(role: &str, label: &str, priority: MessagePriority) -> PrioritizedMessage {
        PrioritizedMessage {
            message: message(role, &labeled(label)),
            priority,
        }
    }

    fn labels(result: &ContextResult) -> Vec<String> {
        result
            .messages
            .iter()
            .map(|m| m.content.split_whitespace().next().unwrap().to_string())
            .collect()
    }

    #[test]
    fn priority_selection_drops_excluded_messages() {
        let manager = manager(10_000, 0);

        let items = vec![
            item("user", "m1", MessagePriority::Medium),
            item("assistant", "m2", MessagePriority::Exclude),
            item("user", "m3", MessagePriority::Medium),
        ];

        let result = manager.prepare_context_with_priorities(&items).unwrap();

        assert_eq!(labels(&result), vec!["m1", "m3"]);
        assert_eq!(result.removed_messages, 1);
        assert!(result.context_is_truncated);
    }

    #[test]
    fn priority_selection_keeps_system_first_and_order_chronological() {
        let manager = manager(10_000, 0);

        let items = vec![
            item("system", "sys", MessagePriority::Medium),
            item("user", "m1", MessagePriority::Low),
            item("assistant", "m2", MessagePriority::High),
            item("user", "m3", MessagePriority::Medium),
        ];

        let result = manager.prepare_context_with_priorities(&items).unwrap();

        assert_eq!(labels(&result), vec!["sys", "m1", "m2", "m3"]);
        assert_eq!(result.removed_messages, 0);
        assert!(!result.context_is_truncated);
    }

    #[test]
    fn high_priority_survives_over_newer_medium_messages() {
        // Budget fits only two 44-token messages.
        let manager = manager(100, 0);

        let items = vec![
            item("user", "m1", MessagePriority::High),
            item("assistant", "m2", MessagePriority::Medium),
            item("user", "m3", MessagePriority::Medium),
            item("assistant", "m4", MessagePriority::Medium),
        ];

        let result = manager.prepare_context_with_priorities(&items).unwrap();

        // Latest (m4) is always kept; High (m1) beats the newer Medium ones.
        assert_eq!(labels(&result), vec!["m1", "m4"]);
        assert_eq!(result.removed_messages, 2);
    }

    #[test]
    fn low_priority_is_dropped_before_medium() {
        let manager = manager(100, 0);

        let items = vec![
            item("user", "m1", MessagePriority::Low),
            item("assistant", "m2", MessagePriority::Medium),
            item("user", "m3", MessagePriority::Medium),
        ];

        let result = manager.prepare_context_with_priorities(&items).unwrap();

        assert_eq!(labels(&result), vec!["m2", "m3"]);
    }

    #[test]
    fn latest_message_is_always_included() {
        let manager = manager(10_000, 0);

        let items = vec![
            item("user", "m1", MessagePriority::Medium),
            item("user", "m2", MessagePriority::Exclude),
        ];

        let result = manager.prepare_context_with_priorities(&items).unwrap();

        assert_eq!(labels(&result), vec!["m1", "m2"]);
    }

    #[test]
    fn errors_when_latest_message_exceeds_budget() {
        let manager = manager(30, 0);

        let items = vec![item("user", "m1", MessagePriority::Medium)];

        assert!(manager.prepare_context_with_priorities(&items).is_err());
    }
}
