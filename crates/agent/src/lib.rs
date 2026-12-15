use evolveai_capabilities::CapabilityDispatcher;
use evolveai_llm::{LlmClient, LlmMessage, LlmTool};
use serde_json::Value;

pub use context::{ContextConfig, ContextManager};

pub struct Agent {
    llm: Box<dyn LlmClient>,
    dispatcher: CapabilityDispatcher,
    model: String,
    max_iterations: usize,
    context_manager: ContextManager,
}

impl Agent {
    pub fn new(
        llm: Box<dyn LlmClient>,
        dispatcher: CapabilityDispatcher,
        model: impl Into<String>,
        context_manager: ContextManager::default(),
    ) -> Self {
        Self {
            llm,
            dispatcher,
            model: model.into(),
            max_iterations: 8,
            context_manager: ContextManager::default(),
        }
    }

    pub async fn chat(&self, messages: &mut Vec<LlmMessage>) -> Result<String, String> {
        let tools = self
            .dispatcher
            .capabilities()
            .into_iter()
            .map(|capability| LlmTool {
                name: capability.name,
                description: capability.description,
                parameters: capability.parameters,
            })
            .collect::<Vec<_>>();

        for _ in 0..self.max_iterations {
            let context = self.context_manager.prepare_context(messages)?;

            let response = self
                .llm
                .chat(&self.model, context.messages, tools.clone())
                .await?;

            if response.tool_calls.is_empty() {
                messages.push(LlmMessage {
                    role: "assistant".to_string(),
                    content: response.content.clone(),
                    tool_calls: Vec::new(),
                    tool_name: None,
                });

                return Ok(response.content);
            }

            // Preserve the assistant's complete tool-call message.
            messages.push(LlmMessage {
                role: "assistant".to_string(),
                content: response.content,
                tool_calls: response.tool_calls.clone(),
                tool_name: None,
            });

            // Execute requested capabilities and return their results.
            for call in response.tool_calls {
                let result = self.dispatcher.execute(&call.name, call.arguments).await;

                let result = match result {
                    Ok(value) => value,
                    Err(error) => serde_json::json!({
                        "error": error
                    }),
                };

                messages.push(LlmMessage {
                    role: "tool".to_string(),
                    content: serde_json::to_string(&result).map_err(|error| error.to_string())?,
                    tool_calls: Vec::new(),
                    tool_name: Some(call.name),
                });
            }
        }

        Err("Agent reached its maximum tool-call iterations. Check tool-call history.".to_string())
    }

    pub async fn chat_stream<F>(
        &self,
        messages: &mut Vec<LlmMessage>,
        mut on_chunk: F,
    ) -> Result<String, String>
    where
        F: FnMut(String) + Send,
    {
        let tools = self
            .dispatcher
            .capabilities()
            .into_iter()
            .map(|capability| LlmTool {
                name: capability.name,
                description: capability.description,
                parameters: capability.parameters,
            })
            .collect::<Vec<_>>();

        let mut final_content = String::new();

        for _ in 0..self.max_iterations {
            let context = self.context_manager.prepare_context(messages)?;

            let response = self
                .llm
                .chat_stream(&self.model, context.messages, tools.clone(), &mut on_chunk)
                .await?;

            if response.tool_calls.is_empty() {
                messages.push(LlmMessage {
                    role: "assistant".to_string(),
                    content: response.content.clone(),
                    tool_calls: Vec::new(),
                    tool_name: None,
                });

                final_content.push_str(&response.content);

                return Ok(final_content);
            }

            messages.push(LlmMessage {
                role: "assistant".to_string(),
                content: response.content,
                tool_calls: response.tool_calls.clone(),
                tool_name: None,
            });

            for call in response.tool_calls {
                let result = self.dispatcher.execute(&call.name, call.arguments).await;

                let result = match result {
                    Ok(value) => value,
                    Err(error) => serde_json::json!({
                        "error": error
                    }),
                };

                messages.push(LlmMessage {
                    role: "tool".to_string(),
                    content: serde_json::to_string(&result).map_err(|error| error.to_string())?,
                    tool_calls: Vec::new(),
                    tool_name: Some(call.name),
                });
            }
        }

        Err("Agent reached its maximum streaming iterations.".to_string())
    }
}
