EvolveAI Development Roadmap

Last updated: December 9, 2026
Project: EvolveAI
Platform: Windows initially
Architecture: Modular Rust workspace
Current focus: Agent Runtime Reliability and MVP Integration

Product Goal

Build a privacy-first local AI intelligence platform that discovers open-weight models, evaluates their suitability for local hardware, and recommends meaningful improvements.

The MVP must demonstrate a complete workflow:

Discover → Research → Evaluate → Personalize → Recommend

All personal evaluation happens locally.

EvolveAI is also evolving into a broader local-first agentic AI harness.

The long-term platform will combine:

Model intelligence.
Hardware intelligence.
Local model management.
Agentic task execution.
Codebase understanding.
User-directed context engineering.
Controlled self-improvement.

The original model intelligence workflow remains the foundation of the MVP. The agent runtime and Harness extend that foundation.

MVP Development
Phase 1 — Foundation and Architecture

Status: COMPLETED

Implemented:

Rust 2024 workspace.
Modular crate structure.
Shared core library.
CLI foundation.
Provider architecture.
Architecture documentation.
Privacy documentation.
Development documentation.
Workspace dependency management.
Phase 2 — Hardware Profiling

Status: SUBSTANTIALLY COMPLETED

Implemented:

CPU detection.
RAM detection.
Storage identification.
GPU enumeration and classification.
Windows dedicated VRAM detection.
Structured hardware profiles.
CLI hardware reporting.
Local hardware profile persistence through the database foundation.
Hardware inspection capability registration.

Remaining:

Additional Windows validation.
Improved hardware detection coverage.
Linux and macOS support.
Phase 3 — Local Model Inventory and Runtime Detection

Status: SUBSTANTIALLY COMPLETED

Implemented:

Ollama runtime detection.
Local endpoint validation.
Windows executable detection.
Ollama model inventory.
Model metadata extraction.
Read-only inventory operations.
Model size formatting.
Local model inventory capability registration.

Remaining:

Additional runtime integrations.
Cross-platform validation.
Improved runtime and installed-model selection.
Integration with automatic agent model selection.
Phase 4 — Minimal Database Foundation

Status: INITIAL FOUNDATION COMPLETED

Implemented:

Database crate.
Initial schema creation.
Schema version initialization.
Database initialization tests.
Local hardware profile persistence.

Development policy:

Defer expanded persistence until a feature genuinely requires it.

Do not build extensive repository abstractions, historical storage, or migration infrastructure prematurely.

Phase 5 — Model Discovery

Status: SUBSTANTIALLY COMPLETED

Crates:

crates/discovery
providers/huggingface
providers/github (future integration)

Implemented:

Hugging Face public model discovery.
Recent model retrieval.
Popular model retrieval.
Trending model retrieval.
Likes-based sorting.
Model filtering.
Text-generation filtering.
Model metadata normalization.
Diverse discovery across multiple sources.
Repository identification.
Discovery capability registration.
CLI discovery command.

Discovery supports configurable:

Result limits.
Sorting strategies.
Minimum downloads.
Minimum likes.
Task filtering.

Remaining:

GitHub discovery integration.
Additional discovery providers.
Expanded fixture-based and mocked API testing.
Improved source attribution and provider consistency.

Requirements:

Discovery must be explicitly initiated.
Retrieve public information only.
Never transmit local user information.
Handle network failures and invalid responses.
Keep provider-specific code isolated.
Phase 6 — Model Research and Intelligence

Status: SUBSTANTIALLY COMPLETED

Crate:

crates/research

Implemented:

Model metadata retrieval.
Architecture identification.
Model type identification.
Parameter-count extraction.
Context-length extraction.
License identification where available.
Model-card metadata.
Benchmark metadata retrieval.
Official benchmark dataset discovery.
Leaderboard retrieval.
Normalized research results.
Research source attribution.

Additional functionality:

Research objectives.
Goal-oriented research.
External research source collection.
Benchmark evidence retrieval.

Remaining:

Broader benchmark normalization.
More consistent source verification.
Improved metadata confidence classification.
Expanded modality identification.
Additional research providers.

Requirements:

Track information sources.
Distinguish confirmed and missing metadata.
Avoid unsupported performance estimates.
Reuse discovered model records.
Phase 7 — Hardware and Model Compatibility

Status: IMPLEMENTED — FURTHER VALIDATION REQUIRED

Crate:

crates/compatibility

Implemented:

Hardware-aware compatibility evaluation.
Model parameter analysis.
Memory requirement estimation.
Compatibility classification.
Estimated memory reporting.
Compatibility explanations.

Compatibility must distinguish:

Technically compatible.
Likely usable.
Recommended for the intended workload.

Remaining:

More comprehensive quantization analysis.
Context-length memory considerations.
Improved VRAM and RAM allocation estimates.
Runtime-specific compatibility.
Expanded calculation tests.
Additional hardware configurations.

Requirements:

All calculations remain local.
Do not claim guaranteed inference performance.
Clearly communicate uncertainty.
Phase 8 — User Goals and Preferences

Status: INITIAL IMPLEMENTATION COMPLETED

Crates:

crates/core
crates/recommendations

Implemented:

Research goal structures.
Goal-oriented research.
General research objectives.
Goal-aware recommendation integration.

Initial workload categories:

General assistance.
Coding.
Reasoning.
Research.
Agent workflows.
Multimodal workloads.

Preference categories:

Model quality.
Inference speed.
Memory efficiency.
Context length.
Reasoning capabilities.
Licensing requirements.

Remaining:

Persistent local preference profiles.
Configurable workload priorities.
Explicit user preference configuration.
Preference-aware scoring.
Tests covering different workload profiles.
Phase 9 — Personalized Recommendations

Status: IMPLEMENTED — MVP VALIDATION REMAINS

Crate:

crates/recommendations

Implemented:

Hardware-aware recommendations.
Installed-model comparisons.
Discovered-model comparisons.
Model research integration.
Compatibility integration.
Recommendation explanations.
Estimated memory reporting.
Already-installed identification.
Recommendation ranking.

The CLI can currently:

Inspect local hardware.
Inventory installed Ollama models.
Discover models across Hugging Face sources.
Research discovered candidates.
Evaluate hardware compatibility.
Generate personalized recommendations.

Remaining:

Comprehensive end-to-end MVP testing.
Preference-aware ranking.
Better explanations of recommendation confidence.
Identification of when an upgrade is unnecessary.
Improved performance and research efficiency.
MVP Definition of Done

A user can discover a public model, research its characteristics, evaluate it against local hardware and existing models, and receive an explainable recommendation based on their goals.

The core functionality exists. The remaining work is validation, refinement, and integration.

Agentic Platform Development

The agentic architecture is a parallel development track built on the existing MVP capabilities.

It must reuse existing functionality rather than duplicate it.

Phase 10 — Capability Infrastructure

Status: COMPLETED

Crate:

crates/capabilities

Implemented:

Capability definitions.
Capability registry.
Capability dispatcher.
Asynchronous capability handlers.
Structured JSON input and output.
Capability registration.
Input validation.
Unknown-field rejection.
Capability metadata.
LLM-facing parameter schemas.

Registered capabilities:

Capability	Function
models.list	Local Ollama model inventory
hardware.scan	Hardware inspection
discovery.search	Hugging Face discovery

Architecture requirement:

Capabilities must be independently executable without requiring MCP.

CLI, agent, and future MCP interfaces must reuse the same underlying implementations.

Phase 11 — Agent Runtime

Status: INITIAL IMPLEMENTATION COMPLETED

Crates:

crates/llm
crates/agent
providers/ollama

Implemented:

LLM abstraction
Provider-independent LlmClient.
Standardized messages.
Standardized tool definitions.
Standardized tool calls.
Standardized LLM responses.
Dynamic dispatch through Box<dyn LlmClient>.
Ollama integration
Ollama chat client.
/api/chat integration.
Structured tool definitions.
Tool-call response parsing.
HTTP error reporting.
Local endpoint validation.
Agent orchestration
Capability discovery.
Dynamic tool-definition generation.
Tool-call execution.
Capability dispatcher integration.
Tool-result insertion into conversation history.
Multi-iteration execution.
Maximum iteration limits.
Error handling.
CLI integration
Interactive chat.
Conversation message handling.
Normal conversational responses.
Capability execution through the agent.

Successfully demonstrated:

Normal chat interaction.
Agent identification of available tools.
Hardware inspection.
Local model inventory.
Hugging Face discovery.
Remaining work
Automatic Ollama model discovery and selection.
Tool-call loop improvements.
Better handling of unsuccessful tool calls.
Capability schema validation.
Improved tool-result processing.
Execution logging.
Cancellation support.
Integration testing.
More robust model-specific tool handling.

The initial runtime works, but reliability improvements are required before expanding agent complexity.

Phase 12 — EvolveAI Harness

Status: PLANNED

The Harness is the next major architectural foundation after Agent Runtime reliability.

It provides the user-facing environment and contextual intelligence.

Initial objectives
Persistent conversations.
Chat history.
Conversation contextualization.
Repository selection.
Codebase indexing.
User-selected files and functions.
Context assembly.
Project rules.
Prompt construction.
Context-window management.
Agent activity visibility.

Preferred initial architecture:

Rust application backend.
SQLite persistence.
Web-based frontend.
Existing Agent Runtime integration.

The Harness must remain separate from the Agent Runtime.

Phase 13 — MCP Integration

Status: PLANNED

Implement:

MCP server adapter.
Capability-to-MCP tool conversion.
MCP request routing.
Standalone MCP server deployment.
Configurable capability groups.
External MCP client connectivity.
Centralized permissions.

MCP remains an optional interface adapter.

All internal functionality must remain directly accessible without MCP.

Phase 14 — Advanced Agentic Capabilities

Status: PLANNED

Potential capabilities:

Persistent long-term memory.
Specialized agents.
Multi-agent coordination.
Task planning and decomposition.
Scheduled tasks.
Event-driven execution.
Advanced model evaluation.
Automatic improvement proposals.
Controlled self-improvement.
Post-MVP Development
Phase 15 — Scheduled Monitoring
Configurable discovery intervals.
Weekly monitoring.
Release deduplication.
Local execution history.
Opt-in network access.
Phase 16 — Reporting
Model comparison reports.
Compatibility reports.
Recommendation summaries.
JSON exports.
Phase 17 — Desktop Application

Framework: Tauri.

Potential functionality:

Hardware dashboard.
Model inventory.
Discovery interface.
Compatibility results.
Personalized recommendations.
Agent chat.
Harness interface.
Privacy controls.

Reuse existing Rust business logic.

Phase 18 — Advanced Intelligence

Potential capabilities:

Local benchmarking.
Performance history.
Regression detection.
Runtime optimization.
Advanced agent evaluation.
Multimodal evaluations.
Model improvement analysis.
Controlled self-improvement.
Development Priorities

The immediate priorities are:

Complete Agent Runtime reliability improvements.
Integrate automatic Ollama model discovery and selection.
Validate the complete model intelligence workflow.
Complete user preference configuration.
Strengthen end-to-end testing.
Begin the Harness foundation.

Do not let database expansion, scheduling, reporting, MCP, or desktop development delay these objectives.

Prefer:

Simple implementations.
Minimal dependencies.
In-memory processing where practical.
Small, testable interfaces.
Incremental functionality.
Reuse of existing crates.

Preserve the existing workspace structure.

Platform Strategy

Windows is the initial development and validation platform.

Linux and macOS support will follow once the core intelligence workflow is established.

Cross-platform abstractions should be maintained where practical.

Privacy Requirements
Hardware profiles remain local.
Installed models remain local.
User preferences remain local.
Compatibility evaluation remains local.
Recommendations remain local.
Discovery retrieves public information only.
No telemetry or analytics.
No automatic cloud synchronization.
Scheduled discovery is opt-in.
External research must not receive private hardware or inventory information without explicit authorization.
Definition of Done

A milestone is complete when:

Functionality is implemented.
Workspace builds.
Relevant tests pass.
Errors are handled.
Privacy requirements are satisfied.
Documentation reflects actual functionality.

Never mark planned functionality as completed.

Distinguish between:

Completed.
Substantially completed.
Initial implementation completed.
Implemented but requiring validation.
Planned.
Current Development Focus

Next milestone: Agent Runtime Reliability and MVP Integration.

The immediate objective is to strengthen the existing agent runtime without introducing unnecessary architectural complexity.

Prioritize:

Ollama model awareness.
Reliable tool execution.
Tool-result and error handling.
Capability schema validation.
Agent integration tests.
Complete model intelligence workflow validation.

After these improvements, begin the EvolveAI Harness.

The long-term objective remains a unified, privacy-first local AI intelligence platform with an independent agent runtime, user-directed context engineering, optional MCP integration, and controlled self-improvement.

END OF EVOLVEAI DEVELOPMENT ROADMAP