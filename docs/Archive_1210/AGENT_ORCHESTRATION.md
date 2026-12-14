# Agent Orchestration

## Purpose

The agent orchestrator is the central coordination engine of EvolveAI.

It connects the LLM to Rust tools and controls the execution lifecycle.

## Interaction Modes

### Manual Interaction

A user submits a request.

The agent determines which tools are necessary and executes permitted
operations.

### Scheduled Interaction

A scheduled task initiates an agent session.

Examples:
- Daily model discovery.
- Weekly model evaluation.
- Hardware capability reassessment.
- Periodic improvement analysis.

### Event-Driven Interaction

System events can initiate agent workflows.

Examples:
- A new model is discovered.
- A model download completes.
- Hardware inventory changes.
- A diagnostic identifies a problem.

## Agent Lifecycle

1. Receive trigger.
2. Load relevant memory.
3. Collect system context.
4. Construct LLM request.
5. Receive model response.
6. Validate tool requests.
7. Execute authorized tools.
8. Return results.
9. Continue reasoning when necessary.
10. Produce a structured outcome.
11. Save relevant findings.

## Execution Controls

The orchestrator must implement:
- Maximum tool-call iterations.
- Execution timeouts.
- Tool permission checks.
- Input validation.
- Structured error handling.
- Cancellation support.
- Execution logging.

## Agent Output

The agent should produce a structured result containing:

- Summary.
- Tools executed.
- Findings.
- Evidence.
- Recommendations.
- Proposed actions.
- Approval requirements.

## Important Rule

The agent is responsible for reasoning and coordination.

Individual Rust tools remain responsible for performing their
specific operations.

The orchestrator must not blindly trust model-generated instructions.
