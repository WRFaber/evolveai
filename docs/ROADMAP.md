# EvolveAI Development Roadmap

## Project Vision

Build a locally operated AI ecosystem that works symbiotically with
the active LLM installation.

EvolveAI provides tools and capabilities.
The LLM provides reasoning.
The orchestrator connects the two.
The user retains control over consequential changes.

## Phase 1: Foundation

Status: In Progress

- [x] Model discovery.
- [x] Hugging Face metadata integration.
- [x] Local Ollama model inventory.
- [x] Initial model recommendations.
- [ ] Documentation architecture.
- [ ] Unified tool interface.
- [ ] Local LLM communication.

## Phase 2: LLM Tool Orchestration

Priority: Highest

Objective: Allow the active local LLM to invoke EvolveAI Rust functions.

Deliverables:
- Ollama provider implementation.
- Common LLM provider interface.
- Tool registry.
- Tool schema definitions.
- Tool-call parsing.
- Tool execution dispatch.
- Multi-step agent loop.
- Execution limits.
- Structured results.

## Phase 3: LLM-Driven Recommendations

Objective: Move recommendation intelligence from static Rust logic
into an LLM-driven research workflow.

The LLM should be able to:

1. Request hardware information.
2. Inspect installed models.
3. Discover available models.
4. Research model capabilities online.
5. Compare available evidence.
6. Evaluate local hardware compatibility.
7. Rank potential improvements.
8. Produce a structured recommendation.

Rust tools provide verified data.
The LLM interprets and compares that data.

## Phase 4: Controlled Model Acquisition

Objective: Convert recommendations into usable local models.

Deliverables:
- Model acquisition planning.
- Ollama model compatibility checks.
- Disk-space validation.
- Download approval.
- Ollama pull integration.
- Download progress.
- Installation verification.
- Local inventory refresh.

The system must verify that the downloaded model is actually usable.

## Phase 5: Continuous Improvement

Objective: Allow EvolveAI to evaluate its own capabilities.

Potential workflows:
- Scheduled discovery.
- Periodic model reassessment.
- Hardware utilization analysis.
- Model performance evaluation.
- Dependency monitoring.
- Improvement proposal generation.
- Repository health checks.

Every improvement should have evidence and a validation plan.

## Phase 6: Advanced Multi-Agent Ecosystem

Future possibilities:
- Specialized research agents.
- Coding agents.
- Model evaluation agents.
- Multiple cooperating local models.
- Role-based model selection.
- Persistent knowledge.
- Task scheduling.
- Resource-aware orchestration.

## Long-Term Goal

EvolveAI becomes an extensible local AI operating ecosystem rather
than a static model discovery application.
