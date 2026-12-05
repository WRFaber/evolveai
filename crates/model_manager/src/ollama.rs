use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;

/// A locally installed model.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct LocalModel {
    pub name: String,
    pub model_id: String,
    pub size_bytes: u64,
    pub modified_at: Option<String>,
    pub format: Option<String>,
    pub family: Option<String>,
    pub parameter_size: Option<String>,
    pub quantization_level: Option<String>,
}

/// Response returned by Ollama's /api/tags endpoint.
#[derive(Debug, Deserialize)]
struct OllamaTagsResponse {
    models: Vec<OllamaModelResponse>,
}

#[derive(Debug, Deserialize)]
struct OllamaModelResponse {
    name: String,
    model: String,
    size: u64,
    modified_at: Option<String>,
    details: Option<OllamaModelDetails>,
}

#[derive(Debug, Deserialize)]
struct OllamaModelDetails {
    format: Option<String>,
    family: Option<String>,
    parameter_size: Option<String>,
    quantization_level: Option<String>,
}

/// Validates that model inventory requests target a local endpoint.
fn validate_local_endpoint(endpoint: &str) -> Result<String, String> {
    let url = reqwest::Url::parse(endpoint.trim())
        .map_err(|_| "Invalid Ollama endpoint URL.".to_string())?;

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
        return Err("Invalid Ollama endpoint URL.".to_string());
    }

    let mut normalized = url.to_string();

    while normalized.ends_with('/') {
        normalized.pop();
    }

    Ok(normalized)
}

/// Retrieves models installed in the local Ollama instance.
///
/// This function performs no downloads or modifications.
pub async fn list_ollama_models(endpoint: &str) -> Result<Vec<LocalModel>, String> {
    let endpoint = validate_local_endpoint(endpoint)?;

    let client = Client::builder()
        .timeout(Duration::from_secs(10))
        .build()
        .map_err(|error| error.to_string())?;

    let response = client
        .get(format!("{}/api/tags", endpoint.trim_end_matches('/')))
        .send()
        .await
        .map_err(|error| format!("Unable to connect to Ollama: {error}"))?;

    if !response.status().is_success() {
        return Err(format!("Ollama returned HTTP status {}", response.status()));
    }

    let inventory = response
        .json::<OllamaTagsResponse>()
        .await
        .map_err(|error| format!("Unable to parse Ollama response: {error}"))?;

    let models = inventory
        .models
        .into_iter()
        .map(|model| {
            let details = model.details.unwrap_or(OllamaModelDetails {
                format: None,
                family: None,
                parameter_size: None,
                quantization_level: None,
            });

            LocalModel {
                name: model.name,
                model_id: model.model,
                size_bytes: model.size,
                modified_at: model.modified_at,
                format: details.format,
                family: details.family,
                parameter_size: details.parameter_size,
                quantization_level: details.quantization_level,
            }
        })
        .collect();

    Ok(models)
}

/// Converts bytes into a human-readable gigabyte value.
pub fn format_model_size(size_bytes: u64) -> String {
    format!("{:.2} GB", size_bytes as f64 / 1_000_000_000.0)
}
