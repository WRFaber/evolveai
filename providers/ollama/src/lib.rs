use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,

    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tool_calls: Vec<ToolCall>,

    #[serde(skip_serializing_if = "Option::is_none")]
    pub tool_name: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolDefinition {
    #[serde(rename = "type")]
    pub tool_type: String,
    pub function: ToolFunction,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolFunction {
    pub name: String,
    pub description: String,
    pub parameters: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub function: ToolCallFunction,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCallFunction {
    pub name: String,
    pub arguments: serde_json::Value,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub tools: Option<Vec<ToolDefinition>>,
    pub stream: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatResponse {
    pub model: String,
    pub message: ResponseMessage,
    pub done: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResponseMessage {
    pub role: String,
    pub content: String,
    #[serde(default)]
    pub tool_calls: Vec<ToolCall>,
}

#[derive(Debug, Clone)]
pub struct OllamaClient {
    client: Client,
    endpoint: String,
}

impl OllamaClient {
    pub fn new(endpoint: &str) -> Result<Self, String> {
        let url = reqwest::Url::parse(endpoint.trim())
            .map_err(|_| "Invalid Ollama endpoint.".to_string())?;

        let is_local = matches!(
            url.host_str(),
            Some("localhost") | Some("127.0.0.1") | Some("::1")
        );

        if url.scheme() != "http" || !is_local {
            return Err("Only local Ollama endpoints are permitted.".to_string());
        }

        if !url.username().is_empty()
            || url.password().is_some()
            || url.query().is_some()
            || url.fragment().is_some()
        {
            return Err("Invalid Ollama endpoint.".to_string());
        }

        let mut endpoint = url.to_string();

        while endpoint.ends_with('/') {
            endpoint.pop();
        }

        let client = Client::builder()
            .timeout(Duration::from_secs(900))
            .build()
            .map_err(|error| error.to_string())?;

        Ok(Self { client, endpoint })
    }

    pub async fn chat(&self, request: ChatRequest) -> Result<ChatResponse, String> {
        let response = self
            .client
            .post(format!("{}/api/chat", self.endpoint))
            .json(&request)
            .send()
            .await
            .map_err(|error| {
    if error.is_timeout() {
        format!(
            "Ollama request timed out after 15 minutes. \
            The model may still be loading or generating. \
            Check Ollama's status and available memory. Details: {error}"
        )
    } else if error.is_connect() {
        format!(
            "Could not connect to Ollama at {}. Details: {error}",
            self.endpoint
        )
    } else {
        format!("Ollama request failed: {error}")
    }
})?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response
                .text()
                .await
                .unwrap_or_else(|error| format!("Unable to read error body: {error}"));

            return Err(format!("Ollama returned HTTP status {}: {}", status, body));
        }

        response
            .json::<ChatResponse>()
            .await
            .map_err(|error| format!("Invalid Ollama response: {error}"))
    }
}
