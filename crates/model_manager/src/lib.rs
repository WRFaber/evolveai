//! evolveai-model-manager
//!
//! Local model inventory and metadata management.

pub mod ollama;

pub use ollama::{
    LocalModel, ModelContextInfo, auto_context_tokens, estimate_kv_cache, format_model_size,
    get_model_context_info, list_ollama_models,
};
