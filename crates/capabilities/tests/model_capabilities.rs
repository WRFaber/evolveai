use evolveai_capabilities::{
    CapabilityDispatcher, CapabilityRegistry, register_model_capabilities,
};

#[tokio::test]
async fn models_list_is_registered() {
    let mut registry = CapabilityRegistry::new();

    register_model_capabilities(&mut registry);

    assert!(registry.contains("models.list"));
}

#[tokio::test]
async fn models_list_rejects_invalid_input() {
    let mut registry = CapabilityRegistry::new();

    register_model_capabilities(&mut registry);

    let dispatcher = CapabilityDispatcher::new(registry);

    let result = dispatcher
        .execute("models.list", serde_json::json!("invalid"))
        .await;

    assert!(result.is_err());
}

#[tokio::test]
async fn unknown_capability_returns_error() {
    let dispatcher = CapabilityDispatcher::new(CapabilityRegistry::new());

    let result = dispatcher
        .execute("unknown.tool", serde_json::Value::Null)
        .await;

    assert!(result.is_err());
}
