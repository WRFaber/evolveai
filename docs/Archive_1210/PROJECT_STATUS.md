# EvolveAI Project Status

## Current Direction

EvolveAI is transitioning from a model discovery and recommendation
application into a locally operated AI orchestration ecosystem.

The existing Rust workspace remains the foundation.

## Existing Capabilities

- Hugging Face model discovery.
- Model metadata retrieval.
- Trending and popular model listings.
- Model recommendation functionality.
- Ollama local model inventory.
- Local model metadata.
- Model size formatting.

## Current Architecture Work

- Documentation established.
- Local LLM integration planned.
- Agent orchestration planned.
- Tool registry planned.
- LLM-driven research planned.
- Controlled model acquisition planned.

## Immediate Next Task

Implement the Ollama tool-calling integration and agent orchestrator.

Start by inspecting the existing workspace manifests and source files.

Do not replace existing discovery or inventory functionality.

## Definition of the Next Milestone

A user should be able to initiate a request that causes the local LLM
to inspect installed models, invoke registered EvolveAI tools, interpret
their results, and produce a recommendation.

The first milestone does not need autonomous downloading.

## Development Philosophy

Build incrementally.

Preserve working code.

Keep the LLM replaceable.

Keep execution controlled.

Make every important operation observable and testable.
