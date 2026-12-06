EvolveAI Development Roadmap
Product Goal

Build a privacy-first local AI intelligence platform that discovers open-weight models, evaluates their suitability for local hardware and recommends meaningful improvements.

The MVP must demonstrate a complete workflow:

Discover → Research → Evaluate → Personalize → Recommend

All personal evaluation happens locally.

Phase 1 — Foundation and Architecture

Status: COMPLETED

Rust 2024 workspace.
Modular crate structure.
Shared core library.
CLI foundation.
Architecture and privacy documentation.
Phase 2 — Hardware Profiling

Status: SUBSTANTIALLY COMPLETED

CPU and RAM detection.
Storage identification.
GPU enumeration and classification.
Windows dedicated VRAM detection.
Structured hardware profiles.
CLI hardware reporting.

Remaining: additional Windows validation and future Linux/macOS support.

Phase 3 — Local Model Inventory and Runtime Detection

Status: SUBSTANTIALLY COMPLETED

Ollama runtime detection.
Local endpoint validation.
Windows executable detection.
Ollama model inventory.
Model metadata extraction.
Read-only inventory operations.

Remaining: additional runtime integrations and cross-platform validation.

Phase 4 — Minimal Database Foundation

Status: INITIAL FOUNDATION COMPLETED

Database crate established.
Initial schema creation.
Schema version initialization.
Database initialization tests.

Development policy: Defer expanded persistence until a feature genuinely requires it.

Do not build extensive repository abstractions, historical storage or migration infrastructure for the MVP prematurely.

MVP Development
Phase 5 — Model Discovery

Status: NEXT

Crates:

discovery
providers/huggingface
providers/github

Objectives:

Retrieve public model information.
Discover model repositories.
Identify model names and sources.
Retrieve available metadata.
Identify updated model records.
Establish a common discovery result.

Initial provider: Hugging Face.

Secondary provider: GitHub.

Requirements:

Discovery must be explicitly initiated.
Retrieve public information only.
Never transmit local user information.
Handle network failures and invalid responses.
Keep provider-specific code isolated.

Completion criteria:

Working Hugging Face discovery.
Structured model results.
Source attribution.
Tests using fixtures or mocked responses.
CLI discovery command.
Phase 6 — Model Research and Intelligence

Status: PLANNED

Crate: research

Objectives:

Normalize model metadata.
Identify architecture and parameter count.
Retrieve context length.
Identify quantization options.
Identify model capabilities and modalities.
Identify licensing.
Collect available benchmark information.

Requirements:

Track information sources.
Distinguish confirmed and missing metadata.
Avoid unsupported performance estimates.
Reuse discovered model records.

Completion criteria:

Standardized model profiles.
Metadata enrichment.
License identification where available.
Clear handling of incomplete information.
Phase 7 — Hardware and Model Compatibility

Status: PLANNED

Crate: compatibility

Objectives:

Estimate model memory requirements.
Evaluate available RAM and VRAM.
Account for quantization and context length.
Consider runtime availability.
Identify likely usable configurations.
Explain compatibility decisions.

Compatibility must distinguish:

Technically compatible.
Likely usable.
Recommended for the intended workload.

Requirements:

All calculations remain local.
Do not claim guaranteed inference performance.
Clearly communicate uncertainty.

Completion criteria:

Working compatibility evaluation.
Explainable results.
Tested memory calculations.
CLI compatibility output.
Phase 8 — User Goals and Preferences

Crates:

core
recommendations

Objectives:

Define user workload profiles.
Support configurable priorities.
Introduce local preference configuration.
Support multiple workload types.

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

Completion criteria:

Defined goal and preference structures.
Configurable local profiles.
Preference-aware evaluation.
Tests covering different workloads.
Phase 9 — Personalized Recommendations

Status: PLANNED — MVP INTEGRATION MILESTONE

Crate: recommendations

Objectives:

Compare discovered models with installed models.
Evaluate hardware compatibility.
Consider user goals.
Identify meaningful improvements.
Explain recommendations.
Identify when upgrading is unnecessary.

Completion criteria:

Working recommendation pipeline.
Existing-model comparisons.
Explainable results.
Useful CLI output.

MVP definition of done: A user can discover a public model, research its characteristics, evaluate it against local hardware and existing models, and receive a recommendation based on their goals.

Post-MVP Development
Phase 10 — Scheduled Monitoring
Configurable discovery intervals.
Weekly monitoring.
Release deduplication.
Local execution history.
Opt-in network access.
Phase 11 — Reporting
Model comparison reports.
Compatibility reports.
Recommendation summaries.
JSON exports.
Phase 12 — Desktop Application

Framework: Tauri.

Hardware dashboard.
Model inventory.
Discovery interface.
Compatibility results.
Personalized recommendations.
Privacy controls.

Reuse existing Rust business logic.

Phase 13 — Advanced Intelligence

Potential capabilities:

Local benchmarking.
Performance history.
Regression detection.
Runtime optimization.
Advanced agent and multimodal evaluations.
Development Priorities

The immediate priority is phases 5–8, followed by phase 9 to complete the MVP.

Do not let database expansion, scheduling, reporting or desktop development delay this workflow.

Prefer:

Simple implementations.
Minimal dependencies.
In-memory processing where practical.
Small, testable interfaces.
Incremental functionality.

Preserve the existing workspace structure.

Platform Strategy

Windows is the initial development and validation platform.

Linux and macOS support will follow once the core intelligence workflow is established.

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
Definition of Done

A milestone is complete when:

Functionality is implemented.
Workspace builds.
Relevant tests pass.
Errors are handled.
Privacy requirements are satisfied.
Documentation reflects actual functionality.

Never mark planned functionality as completed.

Current Development Focus

Next milestone: Phase 5 — Model Discovery.

Begin with Hugging Face public model discovery.

The immediate objective is to make real model information available to EvolveAI's research pipeline without adding unnecessary infrastructure.