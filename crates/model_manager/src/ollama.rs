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

fn remote_endpoints_allowed() -> bool {
    std::env::var("EVOLVEAI_ALLOW_REMOTE_OLLAMA")
        .map(|value| value == "1")
        .unwrap_or(false)
}

/// Validates that model inventory requests target a local endpoint.
fn validate_local_endpoint(endpoint: &str) -> Result<String, String> {
    let url = reqwest::Url::parse(endpoint.trim())
        .map_err(|_| "Invalid Ollama endpoint URL.".to_string())?;

    let allow_remote = remote_endpoints_allowed();

    let is_local = matches!(
        url.host_str(),
        Some("localhost") | Some("127.0.0.1") | Some("::1")
    );

    let scheme_ok = url.scheme() == "http" || (allow_remote && url.scheme() == "https");

    if !scheme_ok || (!is_local && !allow_remote) {
        return Err(
            "Only local Ollama endpoints are permitted. To use a remote server, \
             enable the \"evolveai.ollama.allowRemote\" setting."
                .to_string(),
        );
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

/// What Ollama reports about a model that matters for sizing its context window.
#[derive(Debug, Clone, Copy, Default)]
pub struct ModelContextInfo {
    /// The model's maximum context length, in tokens.
    pub max_context: Option<u32>,
    /// KV-cache bytes that grow with every token of context (f16).
    pub kv_bytes_per_token: Option<u64>,
    /// KV-cache bytes allocated regardless of window size (sliding-window layers).
    pub kv_fixed_bytes: u64,
}

type InfoMap = serde_json::Map<String, serde_json::Value>;

fn find_value<'a>(info: &'a InfoMap, suffix: &str) -> Option<&'a serde_json::Value> {
    info.iter()
        .find(|(key, _)| key.ends_with(suffix))
        .map(|(_, value)| value)
}

fn find_u64(info: &InfoMap, suffix: &str) -> Option<u64> {
    find_value(info, suffix).and_then(|value| value.as_u64())
}

/// A single number applies to every layer; an array gives one value per layer.
fn per_layer(value: Option<&serde_json::Value>, blocks: usize) -> Option<Vec<u64>> {
    match value? {
        serde_json::Value::Array(items) if items.len() == blocks => {
            items.iter().map(|item| item.as_u64()).collect()
        }
        serde_json::Value::Array(_) => None,
        other => other.as_u64().map(|number| vec![number; blocks]),
    }
}

/// Returns (KV bytes per token, fixed KV bytes) at f16, understanding per-layer
/// KV head counts and sliding-window layers.
pub fn estimate_kv_cache(info: &InfoMap) -> (Option<u64>, u64) {
    let Some(blocks) = find_u64(info, ".block_count").map(|value| value as usize) else {
        return (None, 0);
    };

    if blocks == 0 {
        return (None, 0);
    }

    let heads = find_u64(info, ".attention.head_count");

    let kv_heads = per_layer(find_value(info, ".attention.head_count_kv"), blocks)
        .or_else(|| heads.map(|count| vec![count; blocks]));

    let Some(kv_heads) = kv_heads else {
        return (None, 0);
    };

    let head_dim = match (find_u64(info, ".embedding_length"), heads) {
        (Some(embedding), Some(count)) if count > 0 => Some(embedding / count),
        _ => None,
    };

    let key_len = find_u64(info, ".attention.key_length").or(head_dim);
    let value_len = find_u64(info, ".attention.value_length").or(key_len);

    let (Some(key_len), Some(value_len)) = (key_len, value_len) else {
        return (None, 0);
    };

    let key_len_swa = find_u64(info, ".attention.key_length_swa").unwrap_or(key_len);
    let value_len_swa = find_u64(info, ".attention.value_length_swa").unwrap_or(value_len);

    let window = find_u64(info, ".attention.sliding_window");

    let pattern: Option<Vec<bool>> = find_value(info, ".attention.sliding_window_pattern")
        .and_then(|value| value.as_array())
        .filter(|items| items.len() == blocks)
        .and_then(|items| items.iter().map(|item| item.as_bool()).collect());

    let mut per_token = 0u64;
    let mut fixed = 0u64;

    for layer in 0..blocks {
        let sliding = match (&pattern, window) {
            (Some(flags), Some(_)) => flags[layer],
            _ => false,
        };

        if sliding {
            let bytes = kv_heads[layer] * (key_len_swa + value_len_swa) * 2;
            fixed += bytes * window.unwrap_or(0);
        } else {
            per_token += kv_heads[layer] * (key_len + value_len) * 2;
        }
    }

    (Some(per_token), fixed)
}

pub async fn get_model_context_info(
    endpoint: &str,
    model: &str,
) -> Result<ModelContextInfo, String> {
    let endpoint = validate_local_endpoint(endpoint)?;

    let client = Client::builder()
        .timeout(Duration::from_secs(5))
        .build()
        .map_err(|error| error.to_string())?;

    let response = client
        .post(format!("{}/api/show", endpoint.trim_end_matches('/')))
        .json(&serde_json::json!({ "model": model }))
        .send()
        .await
        .map_err(|error| format!("Unable to connect to Ollama: {error}"))?;

    if !response.status().is_success() {
        return Err(format!("Ollama returned HTTP status {}", response.status()));
    }

    let body: serde_json::Value = response
        .json()
        .await
        .map_err(|error| format!("Unable to parse Ollama response: {error}"))?;

    let Some(info) = body.get("model_info").and_then(|value| value.as_object()) else {
        return Ok(ModelContextInfo::default());
    };

    let max_context =
        find_u64(info, ".context_length").map(|value| value.min(u32::MAX as u64) as u32);
    let (kv_bytes_per_token, kv_fixed_bytes) = estimate_kv_cache(info);

    Ok(ModelContextInfo {
        max_context,
        kv_bytes_per_token,
        kv_fixed_bytes,
    })
}

/// Picks a context window that should fit in GPU memory. Deliberately conservative.
pub fn auto_context_tokens(
    vram_bytes: Option<u64>,
    model_size_bytes: Option<u64>,
    info: &ModelContextInfo,
) -> usize {
    const FALLBACK: usize = 16_384;
    const FLOOR: usize = 8_192;
    // Largest size verified to load on a 24 GB card; 65536 failed there.
    const AUTO_CEILING: usize = 32_768;
    const OVERHEAD_BYTES: u64 = 1 << 30;

    let model_max = info
        .max_context
        .map(|value| value as usize)
        .unwrap_or(usize::MAX);

    let (Some(vram), Some(size), Some(kv)) =
        (vram_bytes, model_size_bytes, info.kv_bytes_per_token)
    else {
        return FALLBACK.min(model_max);
    };

    if kv == 0 {
        return FALLBACK.min(model_max);
    }

    let budget = (vram as f64 * 0.85) as u64;
    let free = budget.saturating_sub(size + OVERHEAD_BYTES + info.kv_fixed_bytes);
    let by_memory = (free / kv) as usize;

    by_memory.clamp(FLOOR, AUTO_CEILING).min(model_max)
}

#[cfg(test)]
mod auto_context_tests {
    use super::*;

    const GIB: u64 = 1 << 30;

    fn info(kv: u64, max: u32) -> ModelContextInfo {
        ModelContextInfo {
            max_context: Some(max),
            kv_bytes_per_token: Some(kv),
            kv_fixed_bytes: 0,
        }
    }

    #[test]
    fn sizes_window_from_free_memory() {
        // 24 GiB card, 14 GiB model, 256 KiB per token: roughly 22k tokens.
        let tokens = auto_context_tokens(Some(24 * GIB), Some(14 * GIB), &info(262_144, 262_144));
        assert!((20_000..24_000).contains(&tokens), "got {tokens}");
    }

    #[test]
    fn falls_back_when_memory_is_unknown() {
        assert_eq!(
            auto_context_tokens(None, Some(8 * GIB), &info(131_072, 262_144)),
            16_384
        );
    }

    #[test]
    fn never_goes_below_the_floor() {
        assert_eq!(
            auto_context_tokens(Some(8 * GIB), Some(20 * GIB), &info(131_072, 262_144)),
            8_192
        );
    }

    #[test]
    fn respects_the_model_maximum() {
        assert_eq!(
            auto_context_tokens(Some(24 * GIB), Some(2 * GIB), &info(1_024, 4_096)),
            4_096
        );
    }

    #[test]
    fn auto_never_exceeds_its_ceiling() {
        assert_eq!(
            auto_context_tokens(Some(192 * GIB), Some(2 * GIB), &info(1_024, 1_000_000)),
            32_768
        );
    }

    #[test]
    fn understands_sliding_window_models() {
        // Mirrors the architecture reported for gemma4:26b-a4b.
        let kv_heads: Vec<u64> = (0..30).map(|i| if i % 6 == 5 { 2 } else { 8 }).collect();
        let pattern: Vec<bool> = (0..30).map(|i| i % 6 != 5).collect();

        let value = serde_json::json!({
            "gemma4.block_count": 30,
            "gemma4.attention.head_count": 16,
            "gemma4.attention.head_count_kv": kv_heads,
            "gemma4.attention.key_length": 512,
            "gemma4.attention.value_length": 512,
            "gemma4.attention.key_length_swa": 256,
            "gemma4.attention.value_length_swa": 256,
            "gemma4.attention.sliding_window": 1024,
            "gemma4.attention.sliding_window_pattern": pattern,
            "gemma4.embedding_length": 2816
        });

        let (per_token, fixed) = estimate_kv_cache(value.as_object().unwrap());

        // 5 global layers x 2 KV heads x (512+512) x 2 bytes.
        assert_eq!(per_token, Some(20_480));
        // 25 sliding layers x 8 KV heads x (256+256) x 2 bytes x 1024 positions.
        assert_eq!(fixed, 209_715_200);
    }

    #[test]
    fn plain_models_have_no_fixed_cost() {
        let value = serde_json::json!({
            "llama.block_count": 32,
            "llama.attention.head_count": 32,
            "llama.attention.head_count_kv": 8,
            "llama.embedding_length": 4096
        });

        let (per_token, fixed) = estimate_kv_cache(value.as_object().unwrap());

        // 32 layers x 8 KV heads x (128+128) x 2 bytes.
        assert_eq!(per_token, Some(131_072));
        assert_eq!(fixed, 0);
    }
}

/// Converts bytes into a human-readable gigabyte value.
pub fn format_model_size(size_bytes: u64) -> String {
    format!("{:.2} GB", size_bytes as f64 / 1_000_000_000.0)
}
