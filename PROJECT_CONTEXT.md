EvolveAI — Project Context
Your local AI. Continuously evolving.
1. Project Identity

EvolveAI is a privacy-first, local AI intelligence and improvement platform.

Its purpose is to continuously monitor the open-weight AI ecosystem, evaluate new model releases against a user's local hardware, existing models, inference runtimes, and personal goals, and recommend meaningful improvements.

EvolveAI is not simply a model tracker or leaderboard.

It answers:

"What has changed in the open-weight AI ecosystem, what can my hardware run, and would adopting it meaningfully improve my local AI capabilities?"

The long-term objective is to provide users with an intelligent system that helps them continuously improve their local AI environment while retaining complete control over their hardware information, preferences, models, and data.

2. Core Product Principles
Local-first architecture.
Privacy by design.
Offline functionality wherever possible.
No telemetry or analytics.
No transmission of user hardware information.
No transmission of installed model inventories.
No transmission of user goals or preferences.
Online discovery must be explicitly enabled or initiated.
All evaluation and personalization happens locally.
Recommendations must be explainable.
Modular Rust architecture.
Avoid unnecessary dependencies and complexity.
Prefer reliable, verifiable information over speculative estimates.
Clearly distinguish detected, inferred, and unavailable information.
3. Technology Stack

Primary language:

Rust

Workspace:

Cargo workspace

CLI:

clap

Asynchronous operations:

Tokio

HTTP integration:

reqwest

Serialization:

serde
serde_json

Hardware detection:

sysinfo
wgpu
Platform-specific detection APIs where necessary.

Future desktop application:

Tauri

Future frontend:

To be determined.

Local persistence:

To be determined. Evaluate SQLite as the initial database option.

External model information:

Hugging Face
GitHub
Other providers as justified.

Local inference integrations:

Ollama
llama.cpp
LM Studio
Additional runtimes as appropriate.

Primary development environment:

Windows
VS Code
PowerShell

Windows is the initial development and validation platform. The architecture should remain platform-independent wherever practical.

4. Repository Structure

The established repository structure is:

apps/ cli/

crates/ core/ hardware/ discovery/ research/ recommendations/ compatibility/ model_manager/ runtimes/ scheduler/ database/ reporting/

providers/ huggingface/ github/ ollama/

docs/

tests/ fixtures/

Do not replace or simplify this structure without discussing the architectural consequences first.

The directories represent the intended modular architecture. Not all crates currently contain implemented functionality.

5. Crate Responsibilities

core

Shared types, configuration, traits, errors and application-level interfaces.

hardware

Local CPU, GPU, RAM, storage and operating system detection.

discovery

Model release discovery and source coordination.

research

Model metadata, specifications, benchmarks, licensing and capability research.

recommendations

Personalized model recommendations based on user goals.

compatibility

Hardware, memory, quantization and runtime compatibility.

model_manager

Local model inventory and lifecycle management.

runtimes

Integration with local inference engines.

scheduler

Scheduled and on-demand monitoring and task execution.

database

Local metadata, configuration, history and evaluation persistence.

reporting

Release reports, comparisons and recommendation summaries.

providers/huggingface

Hugging Face integration.

providers/github

GitHub release and repository integration.

providers/ollama

Local Ollama integration.

Crate responsibilities should remain clearly separated. External provider integrations must not introduce remote dependencies into local hardware profiling, compatibility evaluation, or personalized recommendations.

6. Product Capabilities
Local Intelligence
Hardware profiling.
GPU detection and classification.
Local model inventory.
Runtime discovery.
Available resource assessment.
Model compatibility analysis.
Personalized recommendations.
Model Intelligence
Open-weight model discovery.
Model architecture identification.
Parameter and context information.
Quantization availability.
VRAM and RAM requirements.
Benchmark and capability analysis.
License identification.
Release tracking.
Model version and metadata comparison.
Continuous Monitoring
On-demand model discovery.
Weekly scheduled discovery.
Configurable monitoring intervals.
Release deduplication.
Historical release tracking.
Change detection.
Local notifications and reports.
Personalized Recommendations

Evaluate new releases against:

Hardware capabilities.
Available memory.
Existing models.
Inference runtimes.
User-defined goals.
Performance requirements.
Model licensing.
Practical upgrade benefits.

Recommendations must explain why a model is or is not worth adopting.

The system should distinguish between technically compatible models and models that offer meaningful improvements.

7. Privacy Architecture

EvolveAI must never upload personal user data.

The following must remain local:

Hardware profiles.
GPU and CPU information.
Installed model inventories.
User goals.
Preferences.
Runtime configurations.
Evaluation results.
Recommendation history.

Online discovery retrieves public information only.

No telemetry, analytics, automatic cloud synchronization, or remote user profiling.

Online operations must be separated from local evaluation.

Scheduled network discovery must be opt-in.

The application must remain useful without internet access using locally cached information.

Local runtime connections must be explicitly configured and validated. Runtime discovery and model inventory operations must not automatically download, delete, or modify models.

See docs/PRIVACY.md.

8. Current Implementation Status

Implementation status reflects functionality present in the repository, not merely planned architecture.

Completed

Workspace and application foundation

Rust 2024 workspace established.
Modular crate structure registered.
CLI scaffold implemented.
Shared core library implemented.
Asynchronous CLI execution established.

Hardware profiling

CPU identification.
Logical and physical CPU core counts where available.
Operating system and kernel information.
Total and available system RAM.
Storage volume identification and capacity.
GPU enumeration using wgpu.
GPU vendor and device identification.
Integrated, discrete, virtual and CPU adapter classification.
Graphics backend identification.
GPU adapter deduplication across different backends.
Windows DXGI dedicated VRAM detection.
Conservative GPU-to-memory matching.
Hardware profile serialization.
CLI hardware reporting.
Hardware unit tests.

Local runtime integration

Ollama runtime detection through its local version API.
Configurable Ollama endpoint.
Localhost and loopback endpoint validation.
Rejection of remote endpoints.
Rejection of credentials, query parameters and fragments.
Windows Ollama executable detection.
System PATH executable detection.
Runtime error handling.

Local model inventory

Ollama /api/tags integration.
Local model enumeration.
Model identifiers and sizes.
Model format information.
Model family information.
Parameter size metadata.
Quantization metadata.
Human-readable model size formatting.
Read-only inventory operations.

Testing

Hardware unit tests.
Manufacturer identification tests.
GPU serialization tests.
Runtime endpoint validation tests.
Ollama executable detection tests.
Model inventory HTTP integration tests.
Empty inventory handling.
Successful model metadata parsing.
HTTP error handling.
Invalid response handling.
Platform Support

Windows

CPU, memory, OS and storage detection.
GPU enumeration.
Dedicated VRAM detection through DXGI.
Initial Ollama executable detection.

Windows is the initial validated development platform.

Linux

Hardware detection providers remain outstanding.
GPU and VRAM detection remain outstanding.
Runtime executable detection requires platform validation.

macOS

Hardware detection providers remain outstanding.
GPU and unified memory handling remain outstanding.
Runtime executable detection requires platform validation.
Confirmed CLI Commands
evolveai info
evolveai scan
evolveai models
evolveai research
evolveai recommend

Implemented commands:

info
scan
models

Research and recommendation commands currently serve as placeholders until their respective functionality is implemented.

Outstanding Implementation
Open-weight model discovery.
Hugging Face provider integration.
GitHub provider integration.
Model metadata enrichment.
Model licensing research.
Benchmark and capability research.
Hardware/model compatibility evaluation.
Personalized recommendations.
Persistent local model inventory.
Historical release tracking.
Scheduled monitoring.
Local reporting.
Linux hardware support.
macOS hardware support.

Do not assume planned functionality is implemented.

9. Development Phases and Current Progress

EvolveAI follows a phased development approach. Phases build upon the previous foundations while allowing individual components to evolve incrementally.

Phase 1 — Architecture and Workspace Foundation

Status: COMPLETED

Objectives:

Establish the Rust workspace.
Define the modular architecture.
Establish shared application interfaces.
Implement the initial CLI.
Document architecture, privacy and development decisions.
Phase 2 — Local Hardware Intelligence

Status: SUBSTANTIALLY COMPLETED

Objectives:

Identify local hardware.
Establish hardware profile structures.
Detect CPU and memory resources.
Identify storage volumes.
Enumerate graphics adapters.
Identify GPU manufacturers and device types.
Retrieve reliable dedicated VRAM information on Windows.
Provide structured hardware reporting.

Completed functionality is documented in Section 8.

Remaining work:

Additional Windows hardware validation.
Improve GPU identity matching for unusual multi-GPU configurations.
Investigate accelerator capabilities.
Linux hardware providers.
macOS hardware providers.
Cross-platform hardware validation.
Phase 3 — Local Runtime and Model Intelligence

Status: IN PROGRESS

Objectives:

Identify installed local inference runtimes.
Communicate with supported local runtime APIs.
Inventory installed models.
Retrieve model metadata.
Establish a common local model representation.
Support multiple local inference engines.

Completed functionality:

Ollama runtime detection.
Local Ollama executable detection.
Configurable local API endpoint.
Endpoint security validation.
Ollama model inventory.
Model metadata extraction.

Next outstanding tasks:

Validate runtime integration across different Ollama configurations, including Docker-hosted deployments.
Improve runtime detection and error reporting.
Establish a consistent runtime abstraction.
Investigate local model file discovery where appropriate.
Evaluate additional inference runtime integrations.
Expand automated integration testing.
Phase 4 — Open-Weight Model Discovery and Research

Status: NOT STARTED

Objectives:

Integrate public model information sources.
Discover new model releases.
Retrieve model specifications.
Identify model architectures.
Collect parameter and context information.
Identify quantization variants.
Retrieve benchmark information.
Evaluate licensing.
Track model releases and metadata changes.

Initial provider targets:

Hugging Face.
GitHub.

All external discovery must remain opt-in.

Public model information may be retrieved externally, but user hardware profiles, installed models, preferences and recommendations must never be transmitted.

Phase 5 — Hardware and Model Compatibility

Status: NOT STARTED

Objectives:

Evaluate model requirements against local hardware.
Estimate memory requirements.
Evaluate VRAM and RAM constraints.
Assess quantization options.
Evaluate supported inference runtimes.
Distinguish compatible models from impractical configurations.
Provide explainable compatibility results.

All compatibility calculations must happen locally.

Phase 6 — Personalized Recommendations

Status: NOT STARTED

Objectives:

Introduce user-defined AI goals.
Evaluate new models against existing local capabilities.
Identify meaningful improvements.
Compare model capabilities and resource requirements.
Explain recommendation reasoning.
Identify when an upgrade is not worthwhile.

All personalization and recommendation calculations must happen locally.

Phase 7 — Persistence, Monitoring and Reporting

Status: NOT STARTED

Objectives:

Establish local persistence.
Store model metadata and release history.
Cache public discovery information.
Implement release deduplication.
Introduce configurable monitoring intervals.
Support on-demand and scheduled discovery.
Generate local reports and notifications.

Scheduled network operations must be explicitly enabled.

Phase 8 — Desktop Application and Cross-Platform Expansion

Status: NOT STARTED

Objectives:

Introduce a Tauri desktop application.
Develop a suitable frontend.
Provide graphical hardware and model inventories.
Present compatibility evaluations and recommendations.
Expand and validate Linux hardware support.
Expand and validate macOS hardware support.
Maintain feature parity with the CLI where practical.

The desktop application must use the same underlying Rust functionality rather than duplicating business logic.

10. Development Strategy

Development should proceed incrementally, with each milestone tested before moving forward.

The initial implementation and validation environment is Windows using VS Code and PowerShell.

However, platform-specific implementation must remain isolated behind common interfaces wherever practical.

The development process should prioritize:

Correctness.
Privacy.
Maintainability.
Reliable hardware and model information.
Explainable evaluation.
Incremental testing.
Minimal unnecessary dependencies.

Avoid premature optimization and unnecessary complexity.

Do not implement advanced hardware benchmarking or automated model management before the core intelligence and recommendation capabilities are established.

11. AI Collaboration Instructions

Any AI assistant continuing this project must:

Read this file first.
Read the roadmap.
Read the architecture documentation.
Read the privacy requirements.
Inspect the actual repository before proposing changes.
Confirm the current implementation state.
Avoid inventing files or completed features.
Preserve the established directory structure.
Explain architectural changes before implementing them.
Prioritize correctness, maintainability and privacy.
Provide complete files when requesting file replacements.
Provide exact PowerShell commands and instructions.
Work incrementally and test each milestone.

Do not redesign the project from scratch.

Do not add unnecessary abstractions or dependencies.

Do not introduce cloud dependencies into the local core.

Do not transmit user environment information to external services.

When uncertain, ask before making architectural changes.

Repository documentation and actual implementation are the sources of truth.

12. Resuming Development

At the beginning of each new development session:

Read PROJECT_CONTEXT.md.
Read docs/PROJECT_ROADMAP.md.
Read docs/DECISIONS.md.
Read docs/ARCHITECTURE.md.
Read docs/PRIVACY.md.
Inspect the current Cargo workspace configuration.
Check the Git working tree and recent commits.
Inspect relevant source files and tests.
Identify the last completed milestone.
Confirm the next outstanding task.
Continue from the existing implementation.

After each significant milestone, update:

PROJECT_CONTEXT.md
docs/PROJECT_ROADMAP.md
docs/CHANGELOG.md
docs/DECISIONS.md when applicable

Never assume previous conversation history is available.

13. Long-Term Vision

EvolveAI will eventually provide:

A mature Rust CLI.
A Tauri desktop application.
Automated model release monitoring.
Local model intelligence.
Personalized model recommendations.
Hardware-aware compatibility analysis.
Historical performance and release tracking.
A local model management system.
Multiple inference runtime integrations.
Cross-platform hardware intelligence.
A privacy-first AI improvement workflow.

The long-term goal is to help users continuously improve their local AI environments without surrendering control of their hardware information, preferences or data.

EvolveAI should make the local AI ecosystem easier to understand, evaluate and improve while ensuring that users retain ownership and control of their AI environment.