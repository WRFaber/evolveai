use evolveai_compatibility::{
    CompatibilityLevel, CompatibilityResult, evaluate_model_with_metadata, format_memory,
    parse_parameter_count,
};
use evolveai_discovery::{DiscoveredModel, ModelResearch};
use evolveai_hardware::HardwareProfile;
use evolveai_model_manager::LocalModel;

#[derive(Debug, Clone)]
pub struct RecommendationScores {
    pub overall: f64,
    pub capability: f64,
    pub popularity: f64,
    pub hardware: f64,
    pub practicality: f64,
    pub metadata: f64,
    pub maintenance: f64,
}

#[derive(Debug, Clone)]
pub struct ModelRecommendation {
    pub model_id: String,
    pub downloads: Option<u64>,
    pub likes: Option<u64>,
    pub compatibility: CompatibilityResult,
    pub already_installed: bool,
    pub reason: String,
    pub research: Option<ModelResearch>,
    pub scores: RecommendationScores,
    pub signals: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct RecommendationReport {
    pub recommendations: Vec<ModelRecommendation>,
    pub installed_models: Vec<LocalModel>,
    pub hardware_summary: String,
}

fn is_installed(model_id: &str, installed: &[LocalModel]) -> bool {
    let candidate = model_id
        .rsplit('/')
        .next()
        .unwrap_or(model_id)
        .to_ascii_lowercase();

    installed.iter().any(|model| {
        let name = model.name.to_ascii_lowercase();
        let local_id = model.model_id.to_ascii_lowercase();

        name == candidate
            || name.starts_with(&format!("{candidate}:"))
            || local_id.contains(&candidate)
    })
}

/// Extract parameter counts embedded in repository names.
fn parameters_from_model_id(model_id: &str) -> Option<u64> {
    let bytes = model_id.as_bytes();

    for start in 0..bytes.len() {
        if !bytes[start].is_ascii_digit() {
            continue;
        }

        let mut end = start;

        while end < bytes.len() && (bytes[end].is_ascii_digit() || bytes[end] == b'.') {
            end += 1;
        }

        if end < bytes.len() && matches!(bytes[end].to_ascii_uppercase(), b'B' | b'M') {
            let candidate = &model_id[start..=end];

            if let Some(parameters) = parse_parameter_count(candidate) {
                return Some(parameters);
            }
        }
    }

    None
}

fn extract_quantization(model: &DiscoveredModel) -> Option<String> {
    let text = format!("{} {}", model.model_id, model.tags.join(" ")).to_ascii_uppercase();

    for quant in [
        "Q2_K", "Q3_K", "Q4_K", "Q5_K", "Q6_K", "Q8_0", "Q2", "Q3", "Q4", "Q5", "Q6", "Q8", "FP16",
        "BF16", "F16",
    ] {
        if text.contains(quant) {
            return Some(quant.to_string());
        }
    }

    None
}

fn hardware_score(level: &CompatibilityLevel) -> f64 {
    match level {
        CompatibilityLevel::LikelyUsable => 100.0,
        CompatibilityLevel::TightFit => 70.0,
        CompatibilityLevel::Unlikely => 10.0,
        CompatibilityLevel::InsufficientInformation => 45.0,
    }
}

fn capability_score(model: &DiscoveredModel, research: Option<&ModelResearch>) -> f64 {
    let mut score: f64 = 50.0;

    if research.and_then(|r| r.benchmark_data.as_ref()).is_some() {
        score += 25.0;
    }

    if research.and_then(|r| r.architecture.as_ref()).is_some() {
        score += 10.0;
    }

    if model.pipeline_tag.is_some() {
        score += 10.0;
    }

    if research.and_then(|r| r.context_length).is_some() {
        score += 5.0;
    }

    score.min(100.0)
}

fn metadata_score(model: &DiscoveredModel, research: Option<&ModelResearch>) -> f64 {
    let mut available = 0;
    let total = 9;

    available += usize::from(model.author.is_some());
    available += usize::from(model.downloads.is_some());
    available += usize::from(model.likes.is_some());
    available += usize::from(model.trending_score.is_some());
    available += usize::from(model.pipeline_tag.is_some());
    available += usize::from(model.library_name.is_some());
    available += usize::from(!model.tags.is_empty());

    if let Some(research) = research {
        available += usize::from(research.architecture.is_some());
        available += usize::from(research.license.is_some());
    }

    (available as f64 / total as f64) * 100.0
}

fn practicality_score(
    model: &DiscoveredModel,
    research: Option<&ModelResearch>,
    quantization: Option<&str>,
) -> f64 {
    let mut score: f64 = 40.0;

    if model.library_name.is_some() {
        score += 15.0;
    }

    if model.pipeline_tag.is_some() {
        score += 10.0;
    }

    if research.and_then(|r| r.license.as_ref()).is_some() {
        score += 15.0;
    }

    if quantization.is_some() {
        score += 15.0;
    }

    if model
        .tags
        .iter()
        .any(|tag| tag.eq_ignore_ascii_case("gguf"))
    {
        score += 5.0;
    }

    score.min(100.0)
}

fn maintenance_score(model: &DiscoveredModel) -> f64 {
    let mut score: f64 = 40.0;

    if model.last_modified.is_some() {
        score += 40.0;
    }

    if model.trending_score.unwrap_or(0.0) > 0.0 {
        score += 20.0;
    }

    score
}

fn popularity_score(
    model: &DiscoveredModel,
    max_downloads: u64,
    max_likes: u64,
    max_trending: f64,
) -> f64 {
    let downloads = normalize_count(model.downloads.unwrap_or(0), max_downloads);

    let likes = normalize_count(model.likes.unwrap_or(0), max_likes);

    let trending = if max_trending > 0.0 {
        (model.trending_score.unwrap_or(0.0).max(0.0) / max_trending) * 100.0
    } else {
        0.0
    };

    downloads * 0.50 + likes * 0.25 + trending * 0.25
}

fn normalize_count(value: u64, maximum: u64) -> f64 {
    if maximum == 0 {
        return 0.0;
    }

    (value as f64).ln_1p() / (maximum as f64).ln_1p() * 100.0
}

fn overall_score(scores: &RecommendationScores) -> f64 {
    scores.capability * 0.30
        + scores.popularity * 0.20
        + scores.hardware * 0.25
        + scores.practicality * 0.15
        + scores.metadata * 0.05
        + scores.maintenance * 0.05
}

fn build_signals(
    model: &DiscoveredModel,
    research: Option<&ModelResearch>,
    compatibility: &CompatibilityResult,
    already_installed: bool,
) -> Vec<String> {
    let mut signals = Vec::new();

    if research.and_then(|r| r.benchmark_data.as_ref()).is_some() {
        signals.push("Benchmark metadata available".into());
    }

    if research.and_then(|r| r.architecture.as_ref()).is_some() {
        signals.push("Architecture identified".into());
    }

    if research.and_then(|r| r.context_length).is_some() {
        signals.push("Context length identified".into());
    }

    if research.and_then(|r| r.license.as_ref()).is_some() {
        signals.push("License identified".into());
    }

    if extract_quantization(model).is_some() {
        signals.push("Quantization identified".into());
    }

    if model.trending_score.unwrap_or(0.0) > 0.0 {
        signals.push("Trending on Hugging Face".into());
    }

    if model.pipeline_tag.is_some() {
        signals.push(format!(
            "Task: {}",
            model.pipeline_tag.as_deref().unwrap_or("Unknown")
        ));
    }

    if let Some(parameters) = compatibility.parameter_count {
        signals.push(format!(
            "Approximately {:.1}B parameters",
            parameters as f64 / 1_000_000_000.0
        ));
    }

    if let Some(memory) = compatibility.estimated_memory_bytes {
        signals.push(format!("Estimated memory: {}", format_memory(memory)));
    }

    if already_installed {
        signals.push("Matching local model detected".into());
    }

    signals
}

fn build_reason(
    compatibility: &CompatibilityResult,
    scores: &RecommendationScores,
    already_installed: bool,
) -> String {
    if already_installed {
        return "A matching model is already installed. Compare capabilities before considering an upgrade.".into();
    }

    let fit = match compatibility.level {
        CompatibilityLevel::LikelyUsable => "Appears to fit available memory",

        CompatibilityLevel::TightFit => "Potentially usable with limited memory headroom",

        CompatibilityLevel::Unlikely => "Estimated memory requirements exceed available memory",

        CompatibilityLevel::InsufficientInformation => {
            "Hardware compatibility needs further investigation"
        }
    };

    format!(
        "{}. Overall intelligence score: {:.1}/100.",
        fit, scores.overall
    )
}

/// Build recommendations using locally detected hardware,
/// local inventory and public model metadata.
pub fn build_recommendations(
    profile: &HardwareProfile,
    installed: &[LocalModel],
    candidates: Vec<(DiscoveredModel, Option<ModelResearch>)>,
) -> RecommendationReport {
    let max_downloads = candidates
        .iter()
        .filter_map(|(model, _)| model.downloads)
        .max()
        .unwrap_or(0);

    let max_likes = candidates
        .iter()
        .filter_map(|(model, _)| model.likes)
        .max()
        .unwrap_or(0);

    let max_trending = candidates
        .iter()
        .filter_map(|(model, _)| model.trending_score)
        .filter(|value| value.is_finite())
        .fold(0.0_f64, f64::max);

    let mut recommendations = candidates
        .into_iter()
        .map(|(model, research)| {
            let parameter_count = research
                .as_ref()
                .and_then(|details| details.parameter_count.as_deref())
                .and_then(|value| parse_parameter_count(value).map(|count| count.to_string()))
                .or_else(|| {
                    parameters_from_model_id(&model.model_id).map(|count| count.to_string())
                });

            let quantization = extract_quantization(&model);

            let context_length = research.as_ref().and_then(|details| details.context_length);

            let compatibility = evaluate_model_with_metadata(
                profile,
                parameter_count.as_deref(),
                quantization.as_deref(),
                context_length,
            );

            let already_installed = is_installed(&model.model_id, installed);

            let mut scores = RecommendationScores {
                overall: 0.0,
                capability: capability_score(&model, research.as_ref()),
                popularity: popularity_score(&model, max_downloads, max_likes, max_trending),
                hardware: hardware_score(&compatibility.level),
                practicality: practicality_score(
                    &model,
                    research.as_ref(),
                    quantization.as_deref(),
                ),
                metadata: metadata_score(&model, research.as_ref()),
                maintenance: maintenance_score(&model),
            };

            scores.overall = overall_score(&scores);

            if already_installed {
                scores.overall = (scores.overall - 8.0).max(0.0);
            }

            let signals =
                build_signals(&model, research.as_ref(), &compatibility, already_installed);

            let reason = build_reason(&compatibility, &scores, already_installed);

            ModelRecommendation {
                model_id: model.model_id,
                downloads: model.downloads,
                likes: model.likes,
                compatibility,
                already_installed,
                reason,
                research,
                scores,
                signals,
            }
        })
        .collect::<Vec<_>>();

    recommendations.sort_by(|a, b| b.scores.overall.total_cmp(&a.scores.overall));

    let gpu_summary = profile
        .gpus
        .iter()
        .map(|gpu| {
            let memory = gpu
                .dedicated_vram_bytes
                .map(format_memory)
                .unwrap_or_else(|| "VRAM unknown".into());

            format!("{} ({})", gpu.name, memory)
        })
        .collect::<Vec<_>>();

    let hardware_summary = format!(
        "{} | {} | {:.1} GiB RAM available | {}",
        profile.cpu_brand,
        profile.operating_system,
        profile.available_memory_bytes as f64 / 1_073_741_824.0,
        if gpu_summary.is_empty() {
            "GPU information unavailable".into()
        } else {
            gpu_summary.join(", ")
        }
    );

    RecommendationReport {
        recommendations,
        installed_models: installed.to_vec(),
        hardware_summary,
    }
}
