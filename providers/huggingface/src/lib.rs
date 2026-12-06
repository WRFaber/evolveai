use serde::Deserialize;
use serde_json::Value;
use std::time::Duration;

const API_URL: &str = "https://huggingface.co/api/models";
const DATASETS_API: &str = "https://huggingface.co/api/datasets";

const MODEL_EXPAND_FIELDS: &str =
    "author,downloads,likes,trendingScore,lastModified,pipeline_tag,library_name,tags";

fn create_client() -> Result<reqwest::Client, reqwest::Error> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .user_agent("EvolveAI/0.1")
        .build()
}

#[derive(Debug, Clone, Deserialize)]
pub struct HuggingFaceModel {
    pub id: String,

    #[serde(default)]
    pub author: Option<String>,

    #[serde(default, rename = "lastModified")]
    pub last_modified: Option<String>,

    #[serde(default)]
    pub downloads: Option<u64>,

    #[serde(default)]
    pub likes: Option<u64>,

    #[serde(default, rename = "trendingScore")]
    pub trending_score: Option<f64>,

    #[serde(default)]
    pub pipeline_tag: Option<String>,

    #[serde(default)]
    pub library_name: Option<String>,

    #[serde(default)]
    pub tags: Vec<String>,
}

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

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelSort {
    Recent,
    Downloads,
    Likes,
    Trending,
}

impl ModelSort {
    fn api_parameter(self) -> &'static str {
        match self {
            Self::Recent => "lastModified",
            Self::Downloads => "downloads",
            Self::Likes => "likes",
            Self::Trending => "trendingScore",
        }
    }
}

/// Retrieve public models sorted by the selected Hugging Face metric.
pub async fn list_models(
    sort: ModelSort,
    limit: usize,
) -> Result<Vec<HuggingFaceModel>, reqwest::Error> {
    let limit = limit.clamp(1, 100);
    let limit_string = limit.to_string();

    let client = create_client()?;

    let response = client
        .get(API_URL)
        .query(&[
            ("sort", sort.api_parameter()),
            ("direction", "-1"),
            ("limit", limit_string.as_str()),
            ("expand", MODEL_EXPAND_FIELDS),
        ])
        .send()
        .await?
        .error_for_status()?;

    response.json::<Vec<HuggingFaceModel>>().await
}

pub async fn list_popular_models(limit: usize) -> Result<Vec<HuggingFaceModel>, reqwest::Error> {
    list_models(ModelSort::Downloads, limit).await
}

/// Retrieve recently updated public model repositories.
pub async fn list_recent_models(limit: usize) -> Result<Vec<HuggingFaceModel>, reqwest::Error> {
    list_models(ModelSort::Recent, limit).await
}

pub async fn list_trending_models(limit: usize) -> Result<Vec<HuggingFaceModel>, reqwest::Error> {
    list_models(ModelSort::Trending, limit).await
}

pub async fn get_model_details(model_id: &str) -> Result<HuggingFaceModelDetails, reqwest::Error> {
    let client = create_client()?;

    let url = format!("{API_URL}/{model_id}");

    client
        .get(url)
        .send()
        .await?
        .error_for_status()?
        .json::<HuggingFaceModelDetails>()
        .await
}

pub fn filter_text_generation(models: Vec<HuggingFaceModel>) -> Vec<HuggingFaceModel> {
    models
        .into_iter()
        .filter(|model| model.pipeline_tag.as_deref() == Some("text-generation"))
        .collect()
}

#[derive(Debug, Clone, Deserialize)]
pub struct HuggingFaceBenchmarkDataset {
    pub id: String,
}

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

pub async fn list_official_benchmarks() -> Result<Vec<HuggingFaceBenchmarkDataset>, reqwest::Error>
{
    let client = create_client()?;

    client
        .get(DATASETS_API)
        .query(&[("filter", "benchmark:official"), ("limit", "100")])
        .send()
        .await?
        .error_for_status()?
        .json::<Vec<HuggingFaceBenchmarkDataset>>()
        .await
}

pub async fn get_benchmark_leaderboard(
    dataset_id: &str,
) -> Result<Vec<HuggingFaceBenchmarkEntry>, reqwest::Error> {
    let client = create_client()?;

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
mod tests {
    use super::*;

    #[test]
    fn parses_trending_model_metadata() {
        let json = r#"{
            "id": "Qwen/Qwen4-35B-A3B",
            "downloads": 102783,
            "likes": 5663,
            "trendingScore": 4986,
            "pipeline_tag": "image-text-to-text",
            "library_name": "transformers",
            "author": "Qwen"
        }"#;

        let model: HuggingFaceModel = serde_json::from_str(json).unwrap();

        assert_eq!(model.id, "Qwen/Qwen4-35B-A3B");
        assert_eq!(model.trending_score, Some(4986.0));
        assert_eq!(model.downloads, Some(102783));
        assert_eq!(model.likes, Some(5663));
        assert_eq!(model.author.as_deref(), Some("Qwen"));
        assert_eq!(model.pipeline_tag.as_deref(), Some("image-text-to-text"));
    }

    #[test]
    fn parses_fractional_trending_score() {
        let json = r#"{
            "id": "example/model",
            "trendingScore": 506.1
        }"#;

        let model: HuggingFaceModel = serde_json::from_str(json).unwrap();

        assert_eq!(model.trending_score, Some(506.1));
    }

    #[test]
    fn handles_missing_trending_score() {
        let json = r#"{
            "id": "example/model",
            "downloads": 100
        }"#;

        let model: HuggingFaceModel = serde_json::from_str(json).unwrap();

        assert_eq!(model.trending_score, None);
        assert_eq!(model.downloads, Some(100));
    }

    #[test]
    fn supports_all_sort_parameters() {
        assert_eq!(ModelSort::Recent.api_parameter(), "lastModified");
        assert_eq!(ModelSort::Downloads.api_parameter(), "downloads");
        assert_eq!(ModelSort::Likes.api_parameter(), "likes");
        assert_eq!(ModelSort::Trending.api_parameter(), "trendingScore");
    }

    #[test]
    fn parses_detailed_model_metadata() {
        let json = r#"{
            "id": "Qwen/Qwen2.5-7B-Instruct",
            "downloads": 100000,
            "likes": 500,
            "cardData": {"license": "apache-2.0"},
            "config": {"model_type": "qwen2"}
        }"#;

        let model: HuggingFaceModelDetails = serde_json::from_str(json).unwrap();

        assert_eq!(model.downloads, Some(100000));
        assert_eq!(
            model.card_data.as_ref().and_then(|v| v["license"].as_str()),
            Some("apache-2.0")
        );
    }

    #[test]
    fn parses_verified_benchmark_entry() {
        let json = r#"{
            "rank": 1,
            "model_id": "Qwen/Qwen3-8B",
            "value": 85.5,
            "verified": true
        }"#;

        let entry: HuggingFaceBenchmarkEntry = serde_json::from_str(json).unwrap();

        assert_eq!(entry.model_id, "Qwen/Qwen3-8B");
        assert_eq!(entry.value, 85.5);
        assert_eq!(entry.verified, Some(true));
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
