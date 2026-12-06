EvolveAI — Project Context

Your local AI. Continuously evolving.

1. Product Vision

EvolveAI is a privacy-first, local AI intelligence platform.

It helps users understand the open-weight AI ecosystem, discover new models, evaluate compatibility with local hardware, and identify meaningful improvements to their existing AI environment.

Its central question:

What has changed in the open-weight AI ecosystem, what can my hardware run, and would adopting a new model meaningfully improve my local AI capabilities?

EvolveAI is not simply a model tracker or leaderboard. Its value is intelligent, hardware-aware and personalized recommendations.

2. Core Principles
Local-first and privacy by design.
No telemetry, analytics or user-data uploads.
Online discovery must be explicitly initiated or enabled.
Hardware assessment and recommendations happen locally.
Recommendations must explain their reasoning.
Prefer reliable information over speculative estimates.
Clearly distinguish known, inferred and unavailable information.
Keep architecture modular and dependencies minimal.
3. Technology
Language: Rust 2024.
Workspace: Cargo.
CLI: clap.
Async operations: Tokio.
HTTP: reqwest.
Serialization: serde and serde_json.
Hardware: sysinfo, wgpu and platform-specific APIs.
Initial model provider: Hugging Face.
Secondary provider: GitHub.
Local runtime: Ollama.
Future desktop: Tauri.

Development environment: Windows, VS Code and PowerShell.

4. Repository Structure

Preserve the established structure:

apps/cli
crates/core
crates/hardware
crates/discovery
crates/research
crates/recommendations
crates/compatibility
crates/model_manager
crates/runtimes
crates/scheduler
crates/database
crates/reporting
providers/huggingface
providers/github
providers/ollama
docs
tests/fixtures

Not every crate currently contains completed functionality.

5. Current Implementation
Completed

Workspace

Rust workspace and modular crate structure.
Shared core library.
CLI application and asynchronous execution.
Application information command.

Hardware

CPU identification and core counts.
RAM detection.
Storage identification and capacity.
GPU enumeration and classification.
Windows dedicated VRAM detection through DXGI.
GPU deduplication and conservative memory matching.
Hardware profile serialization and CLI reporting.

Local runtimes and models

Ollama runtime detection.
Local endpoint validation.
Windows executable detection.
Ollama model inventory through /api/tags.
Model size, format, family, parameter and quantization metadata.
Read-only inventory operations.

Database foundation

Database crate.
Initial schema creation and versioning.
Database initialization tests.

The database is a minimal foundation, not a completed persistence system.

Testing

Workspace tests pass.
Hardware, database and runtime tests are established.
Ollama HTTP integration tests are implemented.
Existing CLI commands

Implemented:

evolveai info
evolveai scan
evolveai models

Present as placeholders:

evolveai research
evolveai recommend

Do not describe placeholder commands as completed functionality.

6. MVP Development Priorities

The immediate objective is to build the model intelligence and recommendation workflow.

Model discovery: Retrieve public model information from Hugging Face, followed by GitHub.
Model research: Normalize model metadata, architecture, context, quantization, licensing and available benchmarks.
Compatibility: Evaluate model requirements against detected hardware and available runtimes.
User goals: Introduce locally stored or configured workload preferences.
Recommendations: Compare discovered models with installed models and explain worthwhile improvements.

The database must not become a prerequisite for these features. Prefer in-memory processing and simple local configuration where sufficient.

7. Deferred Development

Until the MVP workflow is functional, avoid expanding:

Database infrastructure.
Historical release tracking.
Scheduled monitoring.
Advanced reporting.
Additional inference runtimes.
Advanced benchmarking.
Desktop application.
Cross-platform hardware providers.

Preserve existing architecture and crates. Implement only what the current milestone requires.

8. Privacy Requirements

The following must remain local:

Hardware profiles.
Installed model inventories.
Runtime configurations.
User goals and preferences.
Compatibility results.
Recommendations.

External providers may retrieve public information only.

Never transmit personal environment information to discovery providers.

No automatic model downloads, installations, deletions or modifications.

9. Development Instructions

For every development milestone:

Inspect the existing implementation.
Identify the responsible crate.
Implement the smallest useful increment.
Add relevant tests.
Run formatting, checks and tests.
Update documentation.
Explain any architectural changes before introducing them.

Provide complete replacement files and exact PowerShell commands.

Do not redesign the workspace, invent completed functionality or introduce unnecessary dependencies.

10. Resuming Development

At the beginning of a new session:

Read this file and docs/PROJECT_ROADMAP.md.
Read docs/ARCHITECTURE.md, docs/DECISIONS.md and docs/PRIVACY.md.
Inspect Cargo configuration and the Git working tree.
Review recent commits.
Inspect the relevant implementation and tests.
Confirm the next outstanding milestone.

Immediate next milestone: Phase 5 — Model Discovery.

The goal is to retrieve public model information from Hugging Face and make it available to the research and evaluation pipeline without transmitting any local user information.