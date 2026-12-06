# Local LLM Integration

## Objective

Connect EvolveAI to the locally running language model and allow that
model to use EvolveAI capabilities through structured tool calls.

## Initial Provider

Ollama.

Default endpoint:

http://localhost:11434

The endpoint should be configurable.

## Responsibilities

The LLM provider should:
- Identify available models.
- Communicate with the selected model.
- Send chat messages.
- Supply tool definitions.
- Parse tool calls.
- Return tool results to the model.
- Support multi-step tool interactions.

## Tool Calling Workflow

1. EvolveAI receives a user request or scheduled event.
2. The orchestrator gathers relevant system context.
3. EvolveAI sends the context and registered tools to Ollama.
4. The LLM decides whether tools are needed.
5. EvolveAI validates the requested tool calls.
6. Authorized tools execute.
7. Results are returned to the LLM.
8. The LLM interprets the results.
9. The LLM may request additional tools.
10. The orchestrator returns a final structured result.

## Important Distinction

The LLM determines what information it needs and interprets the results.

Rust functions perform the actual operations.

The LLM should never be treated as the source of truth for:
- Installed models.
- Hardware specifications.
- Download status.
- Available disk space.
- Actual configuration state.

These facts must come from tools.

## Model Independence

Avoid hardcoding model-specific behavior into the orchestrator.

Provider-specific functionality belongs inside the provider implementation.

The agent should communicate through common abstractions.

## Initial Milestone

Implement:
- Ollama chat communication.
- Tool definition serialization.
- Tool-call parsing.
- Tool execution dispatch.
- Tool-result conversation handling.
- Maximum iteration limits.
- Error handling.

## Future Capabilities

- Multiple LLM providers.
- Model selection based on task.
- Role-based model routing.
- Streaming tool interactions.
- Persistent agent sessions.
