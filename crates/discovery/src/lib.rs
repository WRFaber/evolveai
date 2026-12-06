pub mod quality;

pub use quality::{BenchmarkResult, ModelQuality, RankingBasis, rank_models};

pub use self::DiscoveredBenchmark as BenchmarkRecord;

use evolveai_provider_huggingface::{
    HuggingFaceBenchmarkEntry, HuggingFaceModel, HuggingFaceModelDetails, filter_text_generation,
    get_benchmark_leaderboard, get_model_details, list_official_benchmarks, list_popular_models,
    list_recent_models, list_trending_models,
};
use serde_json::Value;

/// Normalized model information used by EvolveAI.
#[derive(Debug, Clone)]
pub struct DiscoveredModel {
    pub model_id: String,
    pub author: Option<String>,
    pub last_modified: Option<String>,
    pub downloads: Option<u64>,
    pub likes: Option<u64>,
    pub trending_score: Option<f64>,
    pub pipeline_tag: Option<String>,
    pub library_name: Option<String>,
    pub tags: Vec<String>,
}

impl From<HuggingFaceModel> for DiscoveredModel {
    fn from(model: HuggingFaceModel) -> Self {
        Self {
            model_id: model.id,
            author: model.author,
            last_modified: model.last_modified,
            downloads: model.downloads,
            likes: model.likes,
            trending_score: model.trending_score,
            pipeline_tag: model.pipeline_tag,
            library_name: model.library_name,
            tags: model.tags,
        }
    }
}

/// Discovery sorting strategy.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiscoverySort {
    Recent,
    Downloads,
    Likes,
    Trending,
}

/// Minimum discovery thresholds.
#[derive(Debug, Clone, Copy)]
pub struct DiscoveryFilters {
    pub minimum_downloads: u64,
    pub minimum_likes: u64,
    pub text_generation_only: bool,
}

impl Default for DiscoveryFilters {
    fn default() -> Self {
        Self {
            minimum_downloads: 1_000,
            minimum_likes: 5,
            text_generation_only: true,
        }
    }
}


/// Discover public models using the selected discovery strategy.
pub async fn discover_models(
    limit: usize,
    sort: DiscoverySort,
    filters: DiscoveryFilters,
) -> Result<Vec<DiscoveredModel>, reqwest::Error> {
    let models = match sort {
        DiscoverySort::Recent => list_recent_models(limit).await?,
        DiscoverySort::Downloads => list_popular_models(limit).await?,
        DiscoverySort::Likes => {
            evolveai_provider_huggingface::list_models(
                evolveai_provider_huggingface::ModelSort::Likes,
                limit,
            )
            .await?
        }
        DiscoverySort::Trending => list_trending_models(limit).await?,
    };

    let models = if filters.text_generation_only {
        filter_text_generation(models)
    } else {
        models
    };

    Ok(models
        .into_iter()
        .filter(|model| {
            model.downloads.unwrap_or(0) >= filters.minimum_downloads
                && model.likes.unwrap_or(0) >= filters.minimum_likes
        })
        .map(DiscoveredModel::from)
        .collect())
}


/// Discover models from multiple Hugging Face discovery sources.
///
/// Results are merged and deduplicated by repository ID.
/// This prevents recommendations from depending exclusively
/// on trending rankings.
pub async fn discover_diverse_models(
    limit_per_source: usize,
    filters: DiscoveryFilters,
) -> Result<Vec<DiscoveredModel>, reqwest::Error> {
    use std::collections::HashMap;

    let mut merged: HashMap<String, DiscoveredModel> = HashMap::new();

    let sources = [
        DiscoverySort::Trending,
        DiscoverySort::Downloads,
        DiscoverySort::Likes,
        DiscoverySort::Recent,
    ];

    for source in sources {
        let models = discover_models(limit_per_source, source, filters).await?;

        for model in models {
            let key = model.model_id.to_ascii_lowercase();

            merged.entry(key).or_insert(model);
        }
    }

    let mut models: Vec<DiscoveredModel> = merged.into_values().collect();

    models.sort_by(|a, b| {
        b.trending_score
            .unwrap_or(0.0)
            .total_cmp(&a.trending_score.unwrap_or(0.0))
            .then_with(|| b.downloads.unwrap_or(0).cmp(&a.downloads.unwrap_or(0)))
            .then_with(|| b.likes.unwrap_or(0).cmp(&a.likes.unwrap_or(0)))
    });

    models.truncate(limit_per_source.saturating_mul(4));

    Ok(models)
}

/// Preserve the original discovery interface.
pub async fn discover_recent_models(limit: usize) -> Result<Vec<DiscoveredModel>, reqwest::Error> {
    discover_models(
        limit,
        DiscoverySort::Recent,
        DiscoveryFilters {
            minimum_downloads: 0,
            minimum_likes: 0,
            text_generation_only: false,
        },
    )
    .await
}

/// A normalized research profile for a model.
#[derive(Debug, Clone)]
pub struct ModelResearch {
    pub model_id: String,
    pub author: Option<String>,
    pub downloads: Option<u64>,
    pub likes: Option<u64>,
    pub last_modified: Option<String>,
    pub pipeline_tag: Option<String>,

    pub architecture: Option<String>,
    pub model_type: Option<String>,
    pub parameter_count: Option<String>,
    pub context_length: Option<u64>,
    pub license: Option<String>,

    pub benchmark_data: Option<Value>,
    pub model_card_metadata: Option<Value>,

    pub source: String,
}

/// Retrieve and normalize detailed model research.
pub async fn research_model(model_id: &str) -> Result<ModelResearch, reqwest::Error> {
    let details = get_model_details(model_id).await?;

    Ok(ModelResearch::from(details))
}

impl From<HuggingFaceModelDetails> for ModelResearch {
    fn from(model: HuggingFaceModelDetails) -> Self {
        let config = model.config.as_ref();
        let card = model.card_data.as_ref();

        let architecture = config
            .and_then(|value| value["architectures"].as_array())
            .and_then(|values| values.first())
            .and_then(Value::as_str)
            .map(String::from);

        let model_type = config
            .and_then(|value| value["model_type"].as_str())
            .map(String::from);

        let parameter_count = config
            .and_then(|value| value["num_parameters"].as_u64())
            .map(|value| value.to_string())
            .or_else(|| {
                card.and_then(|value| value["num_parameters"].as_str())
                    .map(String::from)
            });

        let context_length = config
            .and_then(|value| value["max_position_embeddings"].as_u64())
            .or_else(|| config.and_then(|value| value["max_sequence_length"].as_u64()));

        let license = card
            .and_then(|value| value["license"].as_str())
            .map(String::from);

        let benchmark_data = model.model_index.clone().or(model.eval_results.clone());

        Self {
            model_id: model.id.clone(),
            author: model.author,
            downloads: model.downloads,
            likes: model.likes,
            last_modified: model.last_modified,
            pipeline_tag: model.pipeline_tag,
            architecture,
            model_type,
            parameter_count,
            context_length,
            license,
            benchmark_data,
            model_card_metadata: model.card_data,
            source: format!("https://huggingface.co/{}", model.id),
        }
    }
}

/// A benchmark result retrieved from Hugging Face.
#[derive(Debug, Clone)]
pub struct DiscoveredBenchmark {
    pub model_id: String,
    pub benchmark_id: String,
    pub score: f64,
    pub rank: Option<u64>,
    pub verified: Option<bool>,
    pub submission_source: Option<String>,
    pub filename: Option<String>,
    pub pull_request: Option<u64>,
    pub notes: Option<String>,
    pub source_url: String,
}

/// Retrieve benchmark results from official datasets.
pub async fn discover_benchmark_results(
    dataset_limit: usize,
) -> Result<Vec<DiscoveredBenchmark>, reqwest::Error> {
    let datasets = list_official_benchmarks().await?;
    let mut results = Vec::new();

    for dataset in datasets.into_iter().take(dataset_limit.clamp(1, 100)) {
        let entries = get_benchmark_leaderboard(&dataset.id).await?;

        let source_url = format!("https://huggingface.co/datasets/{}", dataset.id);

        results.extend(
            entries
                .into_iter()
                .filter(|entry| entry.value.is_finite())
                .map(|entry| normalize_benchmark(entry, &dataset.id, &source_url)),
        );
    }

    Ok(results)
}

/// Normalize an individual leaderboard entry.
fn normalize_benchmark(
    entry: HuggingFaceBenchmarkEntry,
    benchmark_id: &str,
    source_url: &str,
) -> DiscoveredBenchmark {
    DiscoveredBenchmark {
        model_id: entry.model_id,
        benchmark_id: benchmark_id.to_string(),
        score: entry.value,
        rank: entry.rank,
        verified: entry.verified,
        submission_source: entry.source,
        filename: entry.filename,
        pull_request: entry.pull_request,
        notes: entry.notes,
        source_url: source_url.to_string(),
    }
}

/// Retrieve benchmark results for one model.
pub async fn research_model_benchmarks(
    model_id: &str,
    dataset_limit: usize,
) -> Result<Vec<DiscoveredBenchmark>, reqwest::Error> {
    let results = discover_benchmark_results(dataset_limit).await?;

    Ok(results
        .into_iter()
        .filter(|result| result.model_id.eq_ignore_ascii_case(model_id))
        .collect())
}
