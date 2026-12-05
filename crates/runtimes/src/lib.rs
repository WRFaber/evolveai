//! evolveai-runtimes
//!
//! Local inference runtime detection.

pub mod ollama;
pub use ollama::{
    OllamaRuntime, default_ollama_endpoint, detect_ollama, detect_ollama_executable,
    validate_endpoint,
};
