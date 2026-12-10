use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::future::Future;
use std::pin::Pin;
use std::sync::Arc;

/// Metadata describing an available capability.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Capability {
    pub name: String,
    pub description: String,
    pub parameters: Value,
}

/// Standard capability execution result.
pub type CapabilityResult = Result<Value, String>;

/// Boxed asynchronous capability handler.
type CapabilityFuture = Pin<Box<dyn Future<Output = CapabilityResult> + Send>>;

type CapabilityHandler = Arc<dyn Fn(Value) -> CapabilityFuture + Send + Sync>;

struct RegisteredCapability {
    metadata: Capability,
    handler: CapabilityHandler,
}

/// Stores available EvolveAI capabilities.
#[derive(Clone, Default)]
pub struct CapabilityRegistry {
    capabilities: HashMap<String, Arc<RegisteredCapability>>,
}

impl CapabilityRegistry {
    pub fn new() -> Self {
        Self::default()
    }

    /// Registers a capability.
    pub fn register<F, Fut>(
        &mut self,
        name: impl Into<String>,
        description: impl Into<String>,
        parameters: Value,
        handler: F,
    ) where
        F: Fn(Value) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = CapabilityResult> + Send + 'static,
    {
        let name = name.into();

        let capability = RegisteredCapability {
            metadata: Capability {
                name: name.clone(),
                description: description.into(),
                parameters,
            },
            handler: Arc::new(move |input| Box::pin(handler(input))),
        };

        self.capabilities.insert(name, Arc::new(capability));
    }

    /// Returns metadata for all registered capabilities.
    pub fn list(&self) -> Vec<Capability> {
        self.capabilities
            .values()
            .map(|capability| capability.metadata.clone())
            .collect()
    }

    /// Checks whether a capability exists.
    pub fn contains(&self, name: &str) -> bool {
        self.capabilities.contains_key(name)
    }

    /// Executes a registered capability.
    pub async fn execute(&self, name: &str, input: Value) -> CapabilityResult {
        let capability = self
            .capabilities
            .get(name)
            .ok_or_else(|| format!("Unknown capability: {name}"))?;

        (capability.handler)(input).await
    }
}

/// Dispatcher used by application interfaces and future agents.
#[derive(Clone)]
pub struct CapabilityDispatcher {
    registry: CapabilityRegistry,
}

impl CapabilityDispatcher {
    pub fn new(registry: CapabilityRegistry) -> Self {
        Self { registry }
    }

    pub async fn execute(&self, name: &str, input: Value) -> CapabilityResult {
        self.registry.execute(name, input).await
    }

    pub fn capabilities(&self) -> Vec<Capability> {
        self.registry.list()
    }
}

/// Registers model management capabilities.
pub fn register_model_capabilities(registry: &mut CapabilityRegistry) {
    registry.register(
        "models.list",
        "Lists models installed in the local Ollama instance.",
        serde_json::json!({
            "type": "object",
            "properties": {
                "endpoint": {
                    "type": "string",
                    "description": "Local Ollama API endpoint"
                }
            }
        }),
        |input: Value| async move {
            // Keep your existing models.list handler here unchanged.
            let default_endpoint = "http://127.0.0.1:11434";

            let endpoint = match input {
                Value::Null => default_endpoint.to_string(),
                Value::Object(mut args) => {
                    let endpoint = match args.remove("endpoint") {
                        None => default_endpoint.to_string(),
                        Some(Value::String(endpoint)) if !endpoint.trim().is_empty() => endpoint,
                        Some(_) => {
                            return Err("The endpoint must be a non-empty string.".to_string());
                        }
                    };

                    if !args.is_empty() {
                        return Err(format!(
                            "Unknown input fields: {:?}",
                            args.keys().collect::<Vec<_>>()
                        ));
                    }

                    endpoint
                }
                _ => return Err("Expected an object containing an optional endpoint.".to_string()),
            };

            let models = evolveai_model_manager::list_ollama_models(&endpoint).await?;
            serde_json::to_value(models).map_err(|error| error.to_string())
        },
    );
}

/// Registers hardware inspection capabilities.
pub fn register_hardware_capabilities(registry: &mut CapabilityRegistry) {
    registry.register(
        "hardware.scan",
        "Inspects local hardware and returns a structured hardware profile.",
        serde_json::json!({
            "type": "object",
            "properties": {}
        }),
        |input: Value| async move {
            if !input.is_null() && input != serde_json::json!({}) {
                return Err("hardware.scan does not accept input parameters.".to_string());
            }

            let profile = evolveai_hardware::HardwareProfile::detect_all().await;

            serde_json::to_value(profile).map_err(|error| error.to_string())
        },
    );
}
/// Registers model discovery capabilities.
pub fn register_discovery_capabilities(registry: &mut CapabilityRegistry) {
    registry.register(
        "discovery.search",
        "Discovers public Hugging Face models using configurable filters and sorting.",
        serde_json::json!({
            "type": "object",
            "properties": {
                "limit": {"type": "integer"},
                "sort": {
                    "type": "string",
                    "enum": ["recent", "downloads", "likes", "trending"]
                },
                "minimum_downloads": {"type": "integer"},
                "minimum_likes": {"type": "integer"},
                "text_generation_only": {"type": "boolean"}
            }
        }),
        |input: Value| async move {
            let mut args = match input {
                Value::Null => serde_json::Map::new(),
                Value::Object(args) => args,
                _ => return Err("Expected an object containing discovery parameters.".to_string()),
            };

            let limit = match args.remove("limit") {
                None => 10,
                Some(value) => value
                    .as_u64()
                    .filter(|value| *value > 0)
                    .ok_or("limit must be a positive integer.")?
                    as usize,
            };

            if limit > 100 {
                return Err("limit cannot exceed 100.".to_string());
            }

            let sort = match args.remove("sort") {
                None => evolveai_discovery::DiscoverySort::Recent,
                Some(Value::String(value)) => match value.as_str() {
                    "recent" => evolveai_discovery::DiscoverySort::Recent,
                    "downloads" => evolveai_discovery::DiscoverySort::Downloads,
                    "likes" => evolveai_discovery::DiscoverySort::Likes,
                    "trending" => evolveai_discovery::DiscoverySort::Trending,
                    _ => return Err("Invalid sort strategy.".to_string()),
                },
                Some(_) => return Err("sort must be a string.".to_string()),
            };

            let minimum_downloads = match args.remove("minimum_downloads") {
                None => 100,
                Some(value) => value
                    .as_u64()
                    .ok_or("minimum_downloads must be an unsigned integer.")?,
            };

            let minimum_likes = match args.remove("minimum_likes") {
                None => 1,
                Some(value) => value
                    .as_u64()
                    .ok_or("minimum_likes must be an unsigned integer.")?,
            };

            let text_generation_only = match args.remove("text_generation_only") {
                None => true,
                Some(Value::Bool(value)) => value,
                Some(_) => return Err("text_generation_only must be a boolean.".to_string()),
            };

            if !args.is_empty() {
                return Err(format!(
                    "Unknown input fields: {:?}",
                    args.keys().collect::<Vec<_>>()
                ));
            }

            let filters = evolveai_discovery::DiscoveryFilters {
                minimum_downloads,
                minimum_likes,
                text_generation_only,
            };

            let models = evolveai_discovery::discover_models(limit, sort, filters)
                .await
                .map_err(|error| error.to_string())?;

            let results: Vec<Value> = models
                .into_iter()
                .map(|model| {
                    serde_json::json!({
                        "model_id": model.model_id,
                        "author": model.author,
                        "last_modified": model.last_modified,
                        "downloads": model.downloads,
                        "likes": model.likes,
                        "trending_score": model.trending_score,
                        "pipeline_tag": model.pipeline_tag,
                        "library_name": model.library_name,
                        "tags": model.tags,
                    })
                })
                .collect();

            Ok(serde_json::json!({
                "count": results.len(),
                "models": results
            }))
        },
    );
}

/// Registers all currently available EvolveAI capabilities.
pub fn register_all_capabilities(registry: &mut CapabilityRegistry) {
    register_model_capabilities(registry);
    register_hardware_capabilities(registry);
    register_discovery_capabilities(registry);
}
