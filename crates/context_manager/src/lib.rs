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

        // Preserve system messages independently of conversation trimming.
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

        let mut selected = Vec::new();

        let system_tokens: usize = system_messages
            .iter()
            .map(Self::estimate_message_tokens)
            .sum();

        if system_tokens >= budget {
            return Err("System instructions exceed the available context budget.".into());
        }

        let remaining_budget = budget - system_tokens;
        let mut used_tokens = system_tokens;

        // Select complete trailing message groups.
        // Assistant tool calls and their tool responses stay together.
        let groups = Self::message_groups(&conversation_messages);

        for group in groups.iter().rev() {
            let group_tokens: usize = group.iter().map(Self::estimate_message_tokens).sum();

            if used_tokens + group_tokens > budget {
                continue;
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

        Ok(ContextResult {
            messages: result_messages,
            estimated_tokens,
            removed_messages,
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
