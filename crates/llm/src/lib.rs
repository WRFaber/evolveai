use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Common message representation across LLM providers.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmMessage {
    pub role: String,
    pub content: String,

    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tool_calls: Vec<LlmToolCall>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_name: Option<String>,
}

/// Provider-independent tool definition.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmTool {
    pub name: String,
    pub description: String,
    pub parameters: Value,
}

/// A tool invocation requested by an LLM.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmToolCall {
    pub name: String,
    pub arguments: Value,
}

/// Standardized LLM response.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LlmResponse {
    pub content: String,
    pub tool_calls: Vec<LlmToolCall>,
}

#[async_trait]
pub trait LlmClient: Send + Sync {
    async fn chat(
        &self,
        model: &str,
        messages: Vec<LlmMessage>,
        tools: Vec<LlmTool>,
    ) -> Result<LlmResponse, String>;

    async fn chat_stream(
        &self,
        model: &str,
        messages: Vec<LlmMessage>,
        tools: Vec<LlmTool>,
        on_chunk: &mut (dyn FnMut(String) + Send),
    ) -> Result<LlmResponse, String>;
}

/// Ollama implementation of the common LLM interface.
pub struct OllamaLlmClient {
    client: evolveai_provider_ollama::OllamaClient,
    num_ctx: Option<u32>,
}

impl OllamaLlmClient {
    pub fn new(endpoint: &str) -> Result<Self, String> {
        Ok(Self {
            client: evolveai_provider_ollama::OllamaClient::new(endpoint)?,
            num_ctx: None,
        })
    }

    pub fn with_num_ctx(mut self, num_ctx: u32) -> Self {
        self.num_ctx = Some(num_ctx);
        self
    }
}

#[async_trait]
impl LlmClient for OllamaLlmClient {
    async fn chat(
        &self,
        model: &str,
        messages: Vec<LlmMessage>,
        tools: Vec<LlmTool>,
    ) -> Result<LlmResponse, String> {
        let messages = messages
            .into_iter()
            .map(|message| evolveai_provider_ollama::ChatMessage {
                role: message.role,
                content: message.content,
                tool_calls: message
                    .tool_calls
                    .into_iter()
                    .map(|call| evolveai_provider_ollama::ToolCall {
                        function: evolveai_provider_ollama::ToolCallFunction {
                            name: call.name,
                            arguments: call.arguments,
                        },
                    })
                    .collect(),
                tool_name: message.tool_name,
            })
            .collect();

        let tools = if tools.is_empty() {
            None
        } else {
            Some(
                tools
                    .into_iter()
                    .map(|tool| evolveai_provider_ollama::ToolDefinition {
                        tool_type: "function".to_string(),
                        function: evolveai_provider_ollama::ToolFunction {
                            name: tool.name,
                            description: tool.description,
                            parameters: tool.parameters,
                        },
                    })
                    .collect(),
            )
        };

        let request = evolveai_provider_ollama::ChatRequest {
            model: model.to_string(),
            messages,
            tools,
            stream: false,
            options: self
                .num_ctx
                .map(|num_ctx| evolveai_provider_ollama::ChatOptions {
                    num_ctx: Some(num_ctx),
                }),
        };

        let response = self.client.chat(request).await?;

        let tool_calls = response
            .message
            .tool_calls
            .into_iter()
            .map(|call| LlmToolCall {
                name: call.function.name,
                arguments: call.function.arguments,
            })
            .collect();

        Ok(LlmResponse {
            content: response.message.content,
            tool_calls,
        })
    }

    async fn chat_stream(
        &self,
        model: &str,
        messages: Vec<LlmMessage>,
        tools: Vec<LlmTool>,
        on_chunk: &mut (dyn FnMut(String) + Send),
    ) -> Result<LlmResponse, String> {
        let messages = messages
            .into_iter()
            .map(|message| evolveai_provider_ollama::ChatMessage {
                role: message.role,
                content: message.content,
                tool_calls: message
                    .tool_calls
                    .into_iter()
                    .map(|call| evolveai_provider_ollama::ToolCall {
                        function: evolveai_provider_ollama::ToolCallFunction {
                            name: call.name,
                            arguments: call.arguments,
                        },
                    })
                    .collect(),
                tool_name: message.tool_name,
            })
            .collect();

        let tools = if tools.is_empty() {
            None
        } else {
            Some(
                tools
                    .into_iter()
                    .map(|tool| evolveai_provider_ollama::ToolDefinition {
                        tool_type: "function".to_string(),
                        function: evolveai_provider_ollama::ToolFunction {
                            name: tool.name,
                            description: tool.description,
                            parameters: tool.parameters,
                        },
                    })
                    .collect(),
            )
        };

        let request = evolveai_provider_ollama::ChatRequest {
            model: model.to_string(),
            messages,
            tools,
            stream: true,
            options: self
                .num_ctx
                .map(|num_ctx| evolveai_provider_ollama::ChatOptions {
                    num_ctx: Some(num_ctx),
                }),
        };

        let response = self
            .client
            .chat_stream(request, |chunk| on_chunk(chunk))
            .await?;

        let tool_calls = response
            .message
            .tool_calls
            .into_iter()
            .map(|call| LlmToolCall {
                name: call.function.name,
                arguments: call.function.arguments,
            })
            .collect();

        Ok(LlmResponse {
            content: response.message.content,
            tool_calls,
        })
    }
}
