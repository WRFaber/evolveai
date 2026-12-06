use crate::DiscoveredModel;

/// A benchmark result from a documented source.
#[derive(Debug, Clone)]
pub struct BenchmarkResult {
    pub model_id: String,
    pub benchmark_name: String,
    pub score: f64,
    pub max_score: f64,
    pub source_url: String,
}

/// Indicates what supports a model's ranking.
#[derive(Debug, Clone, PartialEq)]
pub enum RankingBasis {
    Benchmarked,
    PopularityOnly,
}

/// Quality and popularity ranking for a discovered model.
#[derive(Debug, Clone)]
pub struct ModelQuality {
    pub model_id: String,
    pub benchmark_score: Option<f64>,
    pub benchmarks: Vec<BenchmarkResult>,
    pub popularity_score: f64,
    pub overall_score: f64,
    pub ranking_basis: RankingBasis,
}

/// Rank models using available benchmark and popularity data.
///
/// Benchmarks receive 70% weight when available.
/// Popularity contributes the remaining 30%.
pub fn rank_models(
    models: &[DiscoveredModel],
    benchmarks: &[BenchmarkResult],
) -> Vec<ModelQuality> {
    let max_downloads = models.iter().filter_map(|m| m.downloads).max().unwrap_or(0);

    let max_likes = models.iter().filter_map(|m| m.likes).max().unwrap_or(0);

    let mut rankings: Vec<ModelQuality> = models
        .iter()
        .map(|model| {
            let downloads = normalize_count(model.downloads.unwrap_or(0), max_downloads);

            let likes = normalize_count(model.likes.unwrap_or(0), max_likes);

            let popularity_score = downloads * 0.75 + likes * 0.25;

            // Preserve valid benchmark evidence.
            let model_benchmarks: Vec<BenchmarkResult> = benchmarks
                .iter()
                .filter(|b| b.model_id == model.model_id)
                .filter(|b| {
                    b.max_score.is_finite()
                        && b.max_score > 0.0
                        && b.score.is_finite()
                        && (0.0..=b.max_score).contains(&b.score)
                        && !b.source_url.trim().is_empty()
                })
                .cloned()
                .collect();

            // Calculate normalized benchmark average.
            let benchmark_score = if model_benchmarks.is_empty() {
                None
            } else {
                Some(
                    model_benchmarks
                        .iter()
                        .map(|b| (b.score / b.max_score) * 100.0)
                        .sum::<f64>()
                        / model_benchmarks.len() as f64,
                )
            };

            let (overall_score, ranking_basis) = match benchmark_score {
                Some(score) => (
                    score * 0.70 + popularity_score * 0.30,
                    RankingBasis::Benchmarked,
                ),
                None => (popularity_score, RankingBasis::PopularityOnly),
            };

            ModelQuality {
                model_id: model.model_id.clone(),
                benchmark_score,
                benchmarks: model_benchmarks,
                popularity_score,
                overall_score,
                ranking_basis,
            }
        })
        .collect();

    rankings.sort_by(|a, b| b.overall_score.total_cmp(&a.overall_score));

    rankings
}

/// Normalize popularity using logarithmic scaling.
fn normalize_count(value: u64, maximum: u64) -> f64 {
    if maximum == 0 {
        return 0.0;
    }

    (value as f64).ln_1p() / (maximum as f64).ln_1p() * 100.0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn model(id: &str, downloads: u64, likes: u64) -> DiscoveredModel {
        DiscoveredModel {
            model_id: id.to_string(),
            author: None,
            last_modified: None,
            downloads: Some(downloads),
            likes: Some(likes),
            trending_score: None,
            pipeline_tag: None,
            library_name: None,
            tags: vec![],
        }
    }

    #[test]
    fn benchmarked_models_are_identified() {
        let models = vec![model("author/model", 1000, 100)];

        let benchmarks = vec![BenchmarkResult {
            model_id: "author/model".into(),
            benchmark_name: "Example".into(),
            score: 85.0,
            max_score: 100.0,
            source_url: "https://example.com/benchmark".into(),
        }];

        let results = rank_models(&models, &benchmarks);

        assert_eq!(results[0].ranking_basis, RankingBasis::Benchmarked);

        assert_eq!(results[0].benchmark_score, Some(85.0));
        assert_eq!(results[0].benchmarks.len(), 1);
        assert_eq!(results[0].benchmarks[0].benchmark_name, "Example");
    }

    #[test]
    fn missing_benchmarks_use_popularity_only() {
        let models = vec![
            model("popular/model", 10000, 500),
            model("new/model", 100, 5),
        ];

        let results = rank_models(&models, &[]);

        assert_eq!(results[0].ranking_basis, RankingBasis::PopularityOnly);

        assert!(results[0].benchmark_score.is_none());
        assert!(results[0].benchmarks.is_empty());
    }

    #[test]
    fn invalid_benchmarks_are_ignored() {
        let models = vec![model("author/model", 1000, 100)];

        let benchmarks = vec![BenchmarkResult {
            model_id: "author/model".into(),
            benchmark_name: "Invalid".into(),
            score: 150.0,
            max_score: 100.0,
            source_url: "https://example.com".into(),
        }];

        let results = rank_models(&models, &benchmarks);

        assert_eq!(results[0].benchmark_score, None);

        assert_eq!(results[0].ranking_basis, RankingBasis::PopularityOnly);
    }
}
