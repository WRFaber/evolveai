//! evolveai-model-manager
//!
//! Local model inventory and metadata management.

pub mod ollama;

pub use ollama::{LocalModel, format_model_size, list_ollama_models};
