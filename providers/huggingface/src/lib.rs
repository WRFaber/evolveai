use serde::Deserialize;
use serde_json::Value;
use std::time::Duration;

const API_URL: &str = "https://huggingface.co/api/models";

fn create_client() -> Result<reqwest::Client, reqwest::Error> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .user_agent("EvolveAI/0.1")
        .build()
}

/// A model returned by the public Hugging Face API.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HuggingFaceModel {
    pub id: String,

    #[serde(default)]
    pub author: Option<String>,

    #[serde(default)]
    pub last_modified: Option<String>,

    #[serde(default)]
    pub downloads: Option<u64>,

    #[serde(default)]
    pub likes: Option<u64>,

    #[serde(default)]
    pub pipeline_tag: Option<String>,

    #[serde(default)]
    pub library_name: Option<String>,

    #[serde(default)]
    pub tags: Vec<String>,
}

/// Detailed information about a model repository.
///
/// Complex metadata is retained as JSON so that different
/// model architectures and metadata formats remain supported.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HuggingFaceModelDetails {
    pub id: String,

    #[serde(default)]
    pub author: Option<String>,

    #[serde(default)]
    pub downloads: Option<u64>,

    #[serde(default)]
    pub likes: Option<u64>,

    #[serde(default)]
    pub last_modified: Option<String>,

    #[serde(default)]
    pub pipeline_tag: Option<String>,

    #[serde(default)]
    pub library_name: Option<String>,

    #[serde(default)]
    pub card_data: Option<Value>,

    #[serde(default)]
    pub config: Option<Value>,

    #[serde(rename = "model-index", default)]
    pub model_index: Option<Value>,

    #[serde(default)]
    pub eval_results: Option<Value>,

    #[serde(default)]
    pub tags: Vec<String>,
}

/// Available discovery sorting strategies.
#[derive(Debug, Clone, Copy)]
pub enum ModelSort {
    Recent,
    Downloads,
}

/// Retrieve recently updated public model repositories.
pub async fn list_recent_models(limit: usize) -> Result<Vec<HuggingFaceModel>, reqwest::Error> {
    list_models(ModelSort::Recent, limit).await
}

/// Retrieve popular public model repositories.
pub async fn list_popular_models(limit: usize) -> Result<Vec<HuggingFaceModel>, reqwest::Error> {
    list_models(ModelSort::Downloads, limit).await
}

/// Retrieve models using the selected sorting strategy.
pub async fn list_models(
    sort: ModelSort,
    limit: usize,
) -> Result<Vec<HuggingFaceModel>, reqwest::Error> {
    let limit = limit.clamp(1, 100);
    let limit_string = limit.to_string();

    let sort_field = match sort {
        ModelSort::Recent => "lastModified",
        ModelSort::Downloads => "downloads",
    };

    let client = create_client()?;

    let response = client
        .get(API_URL)
        .query(&[
            ("sort", sort_field),
            ("direction", "-1"),
            ("limit", limit_string.as_str()),
        ])
        .send()
        .await?
        .error_for_status()?;

    response.json::<Vec<HuggingFaceModel>>().await
}

/// Retrieve detailed metadata for one public model repository.
pub async fn get_model_details(model_id: &str) -> Result<HuggingFaceModelDetails, reqwest::Error> {
    let client = create_client()?;

    let url = format!("{API_URL}/{model_id}");

    let response = client.get(url).send().await?.error_for_status()?;

    response.json::<HuggingFaceModelDetails>().await
}

/// Keep models intended for text generation.
pub fn filter_text_generation(models: Vec<HuggingFaceModel>) -> Vec<HuggingFaceModel> {
    models
        .into_iter()
        .filter(|model| model.pipeline_tag.as_deref() == Some("text-generation"))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_detailed_model_metadata() {
        let json = r#"
        {
            "id": "Qwen/Qwen2.5-7B-Instruct",
            "downloads": 100000,
            "likes": 500,
            "pipelineTag": "text-generation",
            "cardData": {
                "license": "apache-2.0"
            },
            "config": {
                "architectures": ["Qwen2ForCausalLM"],
                "model_type": "qwen2",
                "max_position_embeddings": 32768
            }
        }
        "#;

        let model: HuggingFaceModelDetails = serde_json::from_str(json).unwrap();

        assert_eq!(model.id, "Qwen/Qwen2.5-7B-Instruct");

        assert_eq!(model.downloads, Some(100000));

        assert_eq!(
            model
                .card_data
                .as_ref()
                .and_then(|data| data["license"].as_str()),
            Some("apache-2.0")
        );

        assert_eq!(
            model
                .config
                .as_ref()
                .and_then(|data| data["model_type"].as_str()),
            Some("qwen2")
        );
    }

    #[test]
    fn handles_missing_optional_metadata() {
        let json = r#"
        {
            "id": "example/test-model"
        }
        "#;

        let model: HuggingFaceModelDetails = serde_json::from_str(json).unwrap();

        assert_eq!(model.id, "example/test-model");
        assert!(model.card_data.is_none());
        assert!(model.config.is_none());
        assert!(model.model_index.is_none());
    }
}

const DATASETS_API: &str = "https://huggingface.co/api/datasets";

/// An official benchmark dataset on Hugging Face.
#[derive(Debug, Clone, Deserialize)]
pub struct HuggingFaceBenchmarkDataset {
    pub id: String,
}

/// A model result from a benchmark leaderboard.
#[derive(Debug, Clone, Deserialize)]
pub struct HuggingFaceBenchmarkEntry {
    pub rank: Option<u64>,
    pub model_id: String,
    pub value: f64,
    pub verified: Option<bool>,
    pub source: Option<String>,
    pub filename: Option<String>,
    pub pull_request: Option<u64>,
    pub notes: Option<String>,
}

/// Discover official benchmark datasets.
pub async fn list_official_benchmarks() -> Result<Vec<HuggingFaceBenchmarkDataset>, reqwest::Error>
{
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .user_agent("EvolveAI/0.1")
        .build()?;

    client
        .get(DATASETS_API)
        .query(&[("filter", "benchmark:official"), ("limit", "100")])
        .send()
        .await?
        .error_for_status()?
        .json::<Vec<HuggingFaceBenchmarkDataset>>()
        .await
}

/// Retrieve model results for an individual benchmark.
pub async fn get_benchmark_leaderboard(
    dataset_id: &str,
) -> Result<Vec<HuggingFaceBenchmarkEntry>, reqwest::Error> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .user_agent("EvolveAI/0.1")
        .build()?;

    let url = format!("{DATASETS_API}/{dataset_id}/leaderboard");

    client
        .get(url)
        .send()
        .await?
        .error_for_status()?
        .json::<Vec<HuggingFaceBenchmarkEntry>>()
        .await
}

#[cfg(test)]
mod benchmark_tests {
    use super::*;

    #[test]
    fn parses_verified_benchmark_entry() {
        let json = r#"{
            "rank": 1,
            "model_id": "Qwen/Qwen3-8B",
            "value": 85.5,
            "verified": true,
            "source": "model_card",
            "filename": ".eval_results/example.yaml",
            "pull_request": 12,
            "notes": "Verified result"
        }"#;

        let entry: HuggingFaceBenchmarkEntry = serde_json::from_str(json).unwrap();

        assert_eq!(entry.model_id, "Qwen/Qwen3-8B");
        assert_eq!(entry.value, 85.5);
        assert_eq!(entry.verified, Some(true));
        assert_eq!(entry.rank, Some(1));
    }

    #[test]
    fn parses_missing_optional_fields() {
        let json = r#"{
            "model_id": "example/model",
            "value": 72.0
        }"#;

        let entry: HuggingFaceBenchmarkEntry = serde_json::from_str(json).unwrap();

        assert_eq!(entry.verified, None);
        assert_eq!(entry.source, None);
        assert_eq!(entry.rank, None);
    }

    #[test]
    fn parses_benchmark_dataset() {
        let json = r#"{
            "id": "SWE-bench/SWE-bench_Verified"
        }"#;

        let dataset: HuggingFaceBenchmarkDataset = serde_json::from_str(json).unwrap();

        assert_eq!(dataset.id, "SWE-bench/SWE-bench_Verified");
    }
}
