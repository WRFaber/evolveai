# EvolveAI Implementation Plan

## Current Engineering Direction

Do not rebuild the repository from scratch.

Continue developing the existing modular Rust workspace.

Preserve working discovery, provider, and model inventory functionality.

Refactor only where necessary to establish consistent interfaces.

## Immediate Priority: LLM and Agent

Develop these components together:

- crates/llm
- crates/agent

### crates/llm

Responsibilities:
- Common provider interface.
- Ollama integration.
- Chat request and response structures.
- Tool definition structures.
- Tool-call parsing.
- Provider errors.
- Model identification.

### crates/agent

Responsibilities:
- Agent execution loop.
- Tool registry.
- Tool dispatch.
- Conversation management.
- Context construction.
- Iteration limits.
- Execution permissions.
- Structured agent results.

## Suggested Workspace Organization

crates/
    llm/
        src/
            lib.rs
            provider.rs
            models.rs
            messages.rs
            tools.rs
            errors.rs

    agent/
        src/
            lib.rs
            orchestrator.rs
            registry.rs
            execution.rs
            context.rs
            permissions.rs

    model_manager/
        src/
            lib.rs
            ollama.rs

providers/
    ollama/
        src/
            lib.rs

    huggingface/
        src/
            lib.rs

These are proposed organizational boundaries.
Inspect the existing workspace before moving files.

## Integration Sequence

### Milestone 1: Local LLM Communication

- Connect to Ollama.
- Send chat requests.
- Receive responses.
- Identify active model.
- Handle unavailable endpoints.

### Milestone 2: Tool Calling

- Define a common tool structure.
- Register Rust functions.
- Expose tool schemas to Ollama.
- Parse requested tool calls.
- Validate arguments.
- Execute tools.
- Return results to the model.

### Milestone 3: Agent Loop

- Support multiple tool calls.
- Return tool results to the model.
- Continue reasoning.
- Enforce iteration limits.
- Handle failures.

### Milestone 4: Recommendation Agent

Register existing capabilities:

- Hardware discovery.
- Hugging Face discovery.
- Ollama inventory.
- Model metadata.
- Web research.
- Model compatibility evaluation.

Allow the LLM to decide which tools to invoke.

### Milestone 5: Research and Planning

Implement structured recommendations with:
- Evidence.
- Source references.
- Hardware compatibility.
- Estimated resource requirements.
- Confidence.
- Expected benefits.
- Risks.

### Milestone 6: Approved Execution

Implement controlled model acquisition.

The model must not be downloaded merely because it appears in a recommendation.

## Engineering Rules

1. Preserve existing working functionality.
2. Keep provider-specific code isolated.
3. Prefer asynchronous Rust operations.
4. Use structured serialization.
5. Validate every tool argument.
6. Keep model reasoning separate from execution.
7. Test individual tools independently.
8. Log agent activity.
9. Avoid unrestricted shell execution.
10. Require authorization for consequential changes.
