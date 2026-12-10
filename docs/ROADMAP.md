EvolveAI Development Roadmap
Project Vision

Build a locally operated AI intelligence ecosystem that works symbiotically with the active LLM installation.

EvolveAI provides capabilities, information, and controlled execution. The LLM provides reasoning and interpretation. The agent runtime connects the two. The user retains control over consequential operations.

EvolveAI is not intended to be another chatbot. It is an extensible local-first AI platform that allows language models to interact with existing Rust functionality through structured, controlled interfaces.

The long-term objective is to create an intelligent system capable of discovering, researching, evaluating, recommending, and managing AI models while eventually understanding and improving its own software environment.

Phase 1: Foundation and Capability Infrastructure

Status: COMPLETED

Objectives

Establish the modular Rust architecture and provide a unified interface through which EvolveAI functionality can be accessed.

Completed
Rust workspace and modular crate architecture.
Shared core library.
CLI foundation.
Hardware profiling infrastructure.
Local Ollama model inventory.
Hugging Face model discovery integration.
Model research and metadata normalization.
Initial recommendation infrastructure.
Capability registry.
Capability dispatcher.
Asynchronous capability handlers.
Structured capability inputs and outputs.
Capability registration.
Hardware inspection capability.
Local model inventory capability.
Model discovery capability.
Current registered capabilities
models.list
hardware.scan
discovery.search
Architectural result

Existing Rust functionality can be invoked through a centralized capability registry without requiring MCP.

The capability infrastructure is independent of the interface used to access it.

CLI commands and future agents can share the same underlying implementations.

Phase 2: LLM Integration and Agent Runtime

Status: CORE IMPLEMENTATION COMPLETED

Objectives

Allow an active local LLM to reason about available EvolveAI capabilities and invoke them through structured tool calls.

Completed
Dedicated Ollama provider crate.
Common LLM message representation.
Provider-independent LLM interface.
Ollama LLM client implementation.
Structured tool definitions.
Tool-call response parsing.
Capability-to-LLM tool conversion.
Agent implementation.
Capability dispatcher integration.
Multi-step agent execution loop.
Tool-result serialization.
Maximum iteration limit.
Chat message history handling.
CLI conversational interface.
Dynamic local model selection groundwork.
Successful end-to-end testing of all three registered capabilities.
Current architecture

The execution flow is:

User → CLI → Agent → LLM → Tool Call → Capability Dispatcher → Rust Capability → Structured Result → LLM → User

Ollama is the initial provider, not a permanent architectural dependency.

Remaining improvements
Improve model selection and installed-model validation.
Add richer execution logging.
Add cancellation and timeout controls.
Improve tool-call error recovery.
Validate assistant/tool message sequencing.
Improve structured tool-result handling.
Add additional LLM providers when needed.
Phase 3: LLM-Driven Model Intelligence

Priority: NEXT MAJOR DEVELOPMENT OBJECTIVE

Objectives

Connect existing discovery, research, hardware, compatibility, and recommendation functionality into an intelligent model evaluation workflow.

Move beyond simple static model rankings toward evidence-based, LLM-assisted analysis.

The agent should be able to:

Inspect local hardware.
Identify installed Ollama models.
Discover publicly available models.
Research model architectures and capabilities.
Retrieve benchmark information.
Evaluate model requirements against local hardware.
Compare discovered models with installed models.
Consider user workload and preferences.
Identify meaningful improvements.
Produce explainable recommendations.
Planned capabilities
models.recommend
models.research
models.compare
models.compatibility
discovery.benchmarks
preferences.get
Design principles

Rust provides verified information and deterministic calculations.

The LLM interprets evidence, identifies relationships, evaluates trade-offs, and explains recommendations.

Hardware compatibility calculations remain local.

The LLM must distinguish verified facts from estimates and incomplete information.

Completion criteria

A user can ask:

"Evaluate my current AI setup and recommend the best improvements for coding and general assistance."

EvolveAI gathers the necessary information, evaluates available models, and produces a personalized recommendation.

Phase 4: Controlled Model Acquisition
Objectives

Allow users to act on recommendations by acquiring and installing selected models.

Deliverables
Model acquisition planning.
Ollama model compatibility checks.
Disk-space validation.
Model download approval.
Ollama pull integration.
Download progress reporting.
Installation verification.
Local inventory refresh.
Model removal with explicit approval.
Acquisition error recovery.
Safety requirements

Model downloads and installations must require appropriate user authorization.

EvolveAI must verify that an installed model is actually available before reporting successful installation.

No automatic acquisition without user approval.

Phase 5: EvolveAI Harness
Objectives

Develop the persistent user-facing environment that connects conversations, project understanding, and agent execution.

The Harness is a separate architectural component from the Agent Runtime.

Deliverables
Persistent conversations.
Chat history.
Conversation management.
Repository selection.
Codebase exploration.
File and function selection.
Working Context management.
Project Knowledge management.
Context-window budgeting.
Prompt assembly.
Agent activity visibility.
Source-aware context generation.
Context engineering

Working Context is the primary task-specific context collection.

Project Knowledge stores selectively approved, longer-lived architectural information.

Users control what information becomes persistent knowledge.

Generated context must remain traceable to original source files.

Initial technology direction
Rust application backend.
Tauri desktop application.
SQLite for persistence.
Rust-aware source analysis using syn.
Incremental codebase indexing.

The Harness must reuse existing Rust capabilities rather than duplicate their implementations.

Phase 6: Continuous Improvement
Objectives

Allow EvolveAI to evaluate its own capabilities and identify opportunities for improvement.

Potential workflows
Scheduled model discovery.
Periodic model reassessment.
Hardware utilization analysis.
Model performance evaluation.
Dependency monitoring.
Repository health checks.
Improvement proposal generation.
Regression detection.
Automated validation workflows.

Every proposed improvement must have supporting evidence, an implementation plan, and a validation strategy.

Consequential modifications require user approval.

Phase 7: MCP Integration and External Ecosystem
Objectives

Expose EvolveAI capabilities through standardized external interfaces without making MCP a requirement for internal execution.

Deliverables
MCP server adapter.
Capability-to-MCP tool conversion.
Configurable capability exposure.
Standalone MCP deployment.
External MCP client connectivity.
Third-party tool integration.
Shared permission enforcement.

MCP remains an optional interface.

Internal agents continue using the native capability dispatcher.

Phase 8: Advanced Multi-Agent Ecosystem
Future possibilities
Specialized research agents.
Coding agents.
Model evaluation agents.
Multiple cooperating local models.
Role-based model selection.
Persistent long-term knowledge.
Task scheduling.
Resource-aware orchestration.
Agent delegation.
Controlled self-improvement.
Development Priorities

The immediate priorities are:

Complete LLM-driven model intelligence.
Connect existing research and compatibility functionality.
Implement personalized recommendations.
Establish controlled model acquisition.
Develop the EvolveAI Harness.

Avoid allowing database expansion, MCP development, scheduling, or desktop-interface work to delay the core intelligence workflow.

Prefer:

Small, testable implementations.
Reuse of existing Rust functionality.
Minimal additional dependencies.
Local processing wherever practical.
Clear capability boundaries.
Explainable decisions.
Explicit user authorization.
Architectural Principles
Local-first.
Privacy-oriented.
Modular Rust architecture.
Model-independent agent runtime.
Native capability execution.
MCP as an optional interface.
No duplicate business logic.
User-controlled context engineering.
Original source remains authoritative.
Auditable execution.
Human approval for consequential operations.
Reversible operations wherever practical.
Preserve working functionality.
Definition of Long-Term Success

EvolveAI becomes an extensible local AI operating ecosystem.

It understands the user's hardware, discovers available AI models, evaluates their capabilities, recommends improvements, and provides a controlled environment for interacting with local AI systems.

Its agent runtime can operate independently of its user interface, while the Harness provides persistent conversations and contextual understanding.

The user remains in control of their data, models, system resources, and software environment.

Current Development Position

Phase 1: Completed.

Phase 2: Core implementation completed and tested.

Phase 3: Next major development objective.

The immediate focus is connecting the existing model discovery, research, hardware, compatibility, and recommendation components into one coherent LLM-driven intelligence workflow.