use evolveai_llm::LlmMessage;

/// Configuration for conversation context management.
#[derive(Debug, Clone)]
pub struct ContextConfig {
    /// Maximum number of tokens allowed for the context.
    pub max_context_tokens: usize,

    /// Tokens reserved for the model's response.
    pub reserved_response_tokens: usize,

    /// Number of recent conversation turns to preserve.
    pub recent_turns: usize,

    /// Whether system messages must always be preserved.
    pub preserve_system_messages: bool,
}

impl Default for ContextConfig {
    fn default() -> Self {
        Self {
            max_context_tokens: 8192,
            reserved_response_tokens: 2048,
            recent_turns: 6,
            preserve_system_messages: true,
        }
    }
}

/// Manages the messages sent to the language model.
pub struct ContextManager {
    config: ContextConfig,
}

impl ContextManager {
    pub fn new(config: ContextConfig) -> Self {
        Self { config }
    }

    /// Estimates token usage.
    ///
    /// This is intentionally approximate. A model-specific tokenizer
    /// can replace it later.
    pub fn estimate_tokens(messages: &[LlmMessage]) -> usize {
        messages
            .iter()
            .map(|message| {
                let content_tokens = message.content.len().div_ceil(4);

                let tool_tokens = message
                    .tool_calls
                    .iter()
                    .map(|call| {
                        call.name.len().div_ceil(4) + call.arguments.to_string().len().div_ceil(4)
                    })
                    .sum::<usize>();

                content_tokens + tool_tokens + 4
            })
            .sum()
    }

    /// Returns a context that fits within the configured budget.
    ///
    /// System messages are preserved when configured.
    /// Recent conversation turns are prioritized.
    pub fn prepare(&self, messages: &[LlmMessage]) -> Vec<LlmMessage> {
        let available_tokens = self
            .config
            .max_context_tokens
            .saturating_sub(self.config.reserved_response_tokens);

        if Self::estimate_tokens(messages) <= available_tokens {
            return messages.to_vec();
        }

        let mut selected = Vec::new();

        // Preserve system messages.
        if self.config.preserve_system_messages {
            selected.extend(
                messages
                    .iter()
                    .filter(|message| message.role == "system")
                    .cloned(),
            );
        }

        // Identify the latest user messages.
        let recent_user_indices = messages
            .iter()
            .enumerate()
            .filter(|(_, message)| message.role == "user")
            .map(|(index, _)| index)
            .rev()
            .take(self.config.recent_turns)
            .collect::<Vec<_>>();

        let earliest_recent = recent_user_indices
            .last()
            .copied()
            .unwrap_or(messages.len());

        // Keep the recent conversation, including assistant and tool
        // messages that follow the earliest retained user message.
        selected.extend(
            messages[earliest_recent..]
                .iter()
                .filter(|message| !self.config.preserve_system_messages || message.role != "system")
                .cloned(),
        );

        // If even the recent conversation exceeds the budget,
        // preserve the latest messages first.
        while Self::estimate_tokens(&selected) > available_tokens && selected.len() > 1 {
            let removable = selected.iter().position(|message| message.role != "system");

            match removable {
                Some(index) => {
                    selected.remove(index);
                }
                None => break,
            }
        }

        selected
    }
}
