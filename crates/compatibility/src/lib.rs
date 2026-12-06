use evolveai_hardware::HardwareProfile;

const GIB: u64 = 1024 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompatibilityLevel {
    LikelyUsable,
    TightFit,
    Unlikely,
    InsufficientInformation,
}

#[derive(Debug, Clone)]
pub struct CompatibilityResult {
    pub level: CompatibilityLevel,
    pub parameter_count: Option<u64>,
    pub estimated_memory_bytes: Option<u64>,
    pub available_memory_bytes: u64,
    pub explanation: String,
}

/// Parse parameter counts such as 7B, 8.5B, 7000M or raw counts.
pub fn parse_parameter_count(value: &str) -> Option<u64> {
    let value = value.trim().replace(',', "");

    if let Ok(raw) = value.parse::<u64>() {
        return (raw > 0).then_some(raw);
    }

    let split = value.find(|c: char| !c.is_ascii_digit() && c != '.')?;

    let number: f64 = value[..split].parse().ok()?;
    let suffix = value[split..].trim().to_ascii_uppercase();

    let multiplier = match suffix.as_str() {
        "B" | "BN" => 1_000_000_000.0,
        "M" | "MN" => 1_000_000.0,
        "K" => 1_000.0,
        _ => return None,
    };

    let result = number * multiplier;

    if !result.is_finite() || result <= 0.0 || result > u64::MAX as f64 {
        return None;
    }

    Some(result as u64)
}

/// Estimate memory requirements using the available quantization evidence.
pub fn estimate_model_memory(parameters: u64, quantization: Option<&str>) -> u64 {
    let quantization = quantization.unwrap_or("").to_ascii_uppercase();

    let bytes_per_parameter = if quantization.contains("Q2") {
        0.40
    } else if quantization.contains("Q3") {
        0.50
    } else if quantization.contains("Q4") {
        0.70
    } else if quantization.contains("Q5") {
        0.85
    } else if quantization.contains("Q6") {
        0.95
    } else if quantization.contains("Q8") {
        1.10
    } else if quantization.contains("FP16")
        || quantization.contains("BF16")
        || quantization.contains("F16")
    {
        2.10
    } else {
        // Conservative default for an unspecified quantization.
        0.85
    };

    (parameters as f64 * bytes_per_parameter) as u64
}

/// Evaluate compatibility using local hardware and model metadata.
pub fn evaluate_model_with_metadata(
    profile: &HardwareProfile,
    parameter_count: Option<&str>,
    quantization: Option<&str>,
    context_length: Option<u64>,
) -> CompatibilityResult {
    let available_ram = profile.available_memory_bytes;

    let dedicated_vram = profile
        .gpus
        .iter()
        .filter_map(|gpu| gpu.dedicated_vram_bytes)
        .max()
        .unwrap_or(0);

    let available_memory = available_ram.saturating_add(dedicated_vram);

    let parameters = parameter_count.and_then(parse_parameter_count);

    let Some(parameters) = parameters else {
        return CompatibilityResult {
            level: CompatibilityLevel::InsufficientInformation,
            parameter_count: None,
            estimated_memory_bytes: None,
            available_memory_bytes: available_memory,
            explanation: "Model size could not be established from available metadata.".into(),
        };
    };

    let estimated_memory = estimate_model_memory(parameters, quantization);

    let level = if available_memory == 0 {
        CompatibilityLevel::InsufficientInformation
    } else if estimated_memory <= available_memory.saturating_mul(60) / 100 {
        CompatibilityLevel::LikelyUsable
    } else if estimated_memory <= available_memory {
        CompatibilityLevel::TightFit
    } else {
        CompatibilityLevel::Unlikely
    };

    let mut explanation = match level {
        CompatibilityLevel::LikelyUsable => {
            "Estimated model memory is within a conservative portion of available memory."
                .to_string()
        }

        CompatibilityLevel::TightFit => {
            "Model may fit, but memory headroom is limited.".to_string()
        }

        CompatibilityLevel::Unlikely => {
            "Estimated model memory exceeds currently available memory.".to_string()
        }

        CompatibilityLevel::InsufficientInformation => {
            "Insufficient hardware information for a reliable estimate.".to_string()
        }
    };

    if let Some(context) = context_length {
        explanation.push_str(&format!(" Reported context length: {context} tokens."));
    }

    if quantization.is_none() {
        explanation.push_str(" Quantization was not confirmed; a conservative estimate was used.");
    }

    CompatibilityResult {
        level,
        parameter_count: Some(parameters),
        estimated_memory_bytes: Some(estimated_memory),
        available_memory_bytes: available_memory,
        explanation,
    }
}

/// Preserve the original compatibility interface.
pub fn evaluate_model(
    profile: &HardwareProfile,
    parameter_count: Option<&str>,
) -> CompatibilityResult {
    evaluate_model_with_metadata(profile, parameter_count, None, None)
}

pub fn format_memory(bytes: u64) -> String {
    format!("{:.1} GiB", bytes as f64 / GIB as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_common_parameter_formats() {
        assert_eq!(parse_parameter_count("7B"), Some(7_000_000_000));
        assert_eq!(parse_parameter_count("8.5B"), Some(8_500_000_000));
        assert_eq!(parse_parameter_count("7000M"), Some(7_000_000_000));
        assert_eq!(parse_parameter_count("7000000000"), Some(7_000_000_000));
    }

    #[test]
    fn rejects_unknown_parameter_formats() {
        assert_eq!(parse_parameter_count("unknown"), None);
    }

    #[test]
    fn quantization_changes_memory_estimate() {
        let parameters = 7_000_000_000;

        let q4 = estimate_model_memory(parameters, Some("Q4_K_M"));
        let q8 = estimate_model_memory(parameters, Some("Q8_0"));

        assert!(q8 > q4);
    }

    #[test]
    fn unknown_quantization_uses_conservative_estimate() {
        let parameters = 7_000_000_000;

        let estimate = estimate_model_memory(parameters, None);

        assert!(estimate > 0);
    }
}
