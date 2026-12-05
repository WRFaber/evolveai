
# EvolveAI Development Roadmap

## Product Goal

Build a privacy-first local AI intelligence and improvement platform that continuously evaluates developments in the open-weight AI ecosystem against local hardware, installed models, available inference runtimes, and user goals.

EvolveAI aims to answer:

- What new open-weight models are available?
- What can my hardware realistically run?
- How do new models compare with my existing models?
- Would adopting a new model meaningfully improve my local AI capabilities?
- Which improvements are worth pursuing?

The platform will perform hardware assessment, model evaluation, compatibility analysis, and personalized recommendations locally.

---

# PHASE 1 — Foundation and Architecture

**Status: COMPLETED**

Objectives:
- Establish the Rust 2024 Cargo workspace.
- Establish the modular crate architecture.
- Define crate responsibilities.
- Establish shared application configuration.
- Establish error handling conventions.
- Establish testing conventions.
- Establish privacy boundaries.
- Establish project documentation.

Implemented:
- Cargo workspace and crate structure.
- Shared core library.
- CLI application using clap.
- Workspace dependency management.
- Modular application architecture.
- Project context and roadmap documentation.
- Privacy-first architectural principles.

Completion criteria:
- Registered workspace crates compile.
- CLI builds and runs.
- Shared core library is functional.
- Architecture and privacy requirements are documented.

---

# PHASE 2 — Hardware Profiling

**Status: WINDOWS IMPLEMENTATION SUBSTANTIALLY COMPLETED**

Crate: `hardware`

Objectives:
- Identify local hardware.
- Establish available system resources.
- Detect graphics adapters.
- Identify GPU memory where reliable information is available.
- Produce a structured hardware profile.

Implemented:
- Operating system detection.
- CPU identification.
- Logical and physical CPU core counts.
- Total and available system RAM.
- Storage volume identification.
- Storage capacity and available space.
- GPU enumeration using wgpu.
- GPU manufacturer identification.
- GPU device identification.
- Integrated, discrete, virtual, and CPU adapter classification.
- Graphics backend identification.
- GPU adapter deduplication across backends.
- Windows DXGI dedicated VRAM detection.
- Conservative GPU-to-memory matching.
- Hardware profile serialization.
- CLI hardware reporting.
- Unit tests.

### Remaining Work

Windows:
- Additional hardware configuration validation.
- Improve GPU identity matching for unusual multi-GPU configurations.
- Investigate additional accelerator capabilities.
- Validate VRAM reporting across supported GPU vendors.

Linux:
- GPU enumeration validation.
- Dedicated VRAM detection.
- Platform-specific hardware providers.

macOS:
- GPU detection.
- Unified memory reporting.
- Apple Silicon hardware identification.

Platform implementation order:
1. Windows.
2. Linux.
3. macOS.

GPU priorities:
1. NVIDIA.
2. AMD.
3. Intel.

Completion criteria:
- Structured hardware profile.
- Reliable Windows hardware reporting.
- Graceful handling of unavailable information.
- Verified offline operation.
- Unit and integration tests.

---

# PHASE 3 — Local Model Inventory and Runtime Detection

**Status: IN PROGRESS**

Crates:
- `model_manager`
- `runtimes`
- `providers/ollama`

Objectives:
- Identify installed local inference runtimes.
- Detect locally installed models.
- Retrieve model metadata.
- Identify model formats and quantization.
- Establish a structured local model inventory.
- Identify runtime endpoints and installation locations.

### Implemented

Ollama runtime:
- Local Ollama API detection.
- Runtime version identification.
- Configurable local endpoint.
- Endpoint validation.
- Localhost-only endpoint restrictions.
- Request timeouts.
- Windows executable detection.
- PATH-based executable detection.
- Read-only runtime discovery.

Ollama model inventory:
- Installed model enumeration through `/api/tags`.
- Model names and identifiers.
- Model storage sizes.
- Modification timestamps.
- Model formats.
- Model families.
- Parameter sizes.
- Quantization levels.
- Human-readable model size formatting.

CLI:
- `evolveai models`
- Configurable Ollama endpoint.
- Runtime availability reporting.
- Installed model inventory reporting.
- Graceful API error handling.

### Remaining Work

- Additional runtime detection.
- Local model file discovery.
- Model storage location identification.
- Additional model format identification.
- Inventory normalization across runtimes.
- More comprehensive runtime validation.

Future runtime integrations:
- llama.cpp.
- LM Studio.
- Additional local inference engines as justified.

Requirements:
- Read-only discovery.
- No automatic downloads.
- No modifications to existing installations.
- No external transmission of local model information.
- Graceful handling of unavailable runtimes and inaccessible directories.

Completion criteria:
- Structured runtime inventory.
- Structured local model inventory.
- Reliable Ollama integration.
- Unit and integration tests.
- Local-only scanning.

---

# PHASE 4 — Local Database and Persistence

**Status: PLANNED**

Crate: `database`

Objectives:
- Establish persistent local storage.
- Store hardware profiles.
- Store installed model inventories.
- Store runtime configurations.
- Store model metadata.
- Store user preferences.
- Store evaluation results.
- Store historical discoveries.
- Support database migrations.
- Support backup and recovery.

Initial database candidate:
- SQLite.

Requirements:
- No external database dependency.
- Local storage only.
- Versioned schema migrations.
- Safe database initialization.
- Reliable data recovery.

Completion criteria:
- Functional local database.
- Schema migrations.
- Repository abstractions where justified.
- Database tests.
- Persistent hardware and model profiles.

---

# PHASE 5 — Model Discovery

**Status: PLANNED**

Crate: `discovery`

Providers:
- Hugging Face.
- GitHub.
- Additional public sources as justified.

Objectives:
- Discover new open-weight models.
- Identify new model repositories.
- Detect updated releases.
- Track model publication dates.
- Identify model source information.
- Deduplicate discovered models.
- Support incremental discovery.
- Cache discovery results locally.

Requirements:
- Online discovery must be explicitly initiated or enabled.
- Only public model information is retrieved.
- No hardware information is transmitted.
- No installed model inventory is transmitted.
- No user preferences are transmitted.
- Discovery results are stored locally.

Completion criteria:
- On-demand model discovery.
- Source attribution.
- Release deduplication.
- Local metadata caching.
- Offline access to previously discovered information.

---

# PHASE 6 — Model Research and Intelligence

**Status: PLANNED**

Crate: `research`

Objectives:
- Identify model architectures.
- Identify parameter counts.
- Identify supported context lengths.
- Identify available quantizations.
- Identify supported modalities.
- Identify model capabilities.
- Collect benchmark information.
- Identify licensing terms.
- Track model releases.
- Record source reliability and metadata provenance.

Model information should be normalized into a consistent internal representation.

Completion criteria:
- Standardized model profiles.
- Architecture identification.
- Capability metadata.
- License information.
- Source tracking.
- Missing-data handling.
- Evidence and confidence tracking.

---

# PHASE 7 — Model Compatibility Engine

**Status: PLANNED**

Crate: `compatibility`

Objectives:
- Estimate model memory requirements.
- Evaluate available system RAM.
- Evaluate available GPU memory.
- Account for model quantization.
- Account for context length.
- Estimate runtime overhead.
- Evaluate inference engine support.
- Identify potential CPU offloading.
- Identify compatible and incompatible models.
- Explain compatibility decisions.

Compatibility assessments must distinguish between:

1. Technically compatible.
2. Likely usable.
3. Recommended for the intended workload.

The system must avoid unsupported performance guarantees.

Completion criteria:
- Hardware-aware compatibility analysis.
- Explainable decisions.
- Memory requirement estimates.
- Runtime compatibility assessments.
- Tested calculations.

---

# PHASE 8 — User Goals and Preferences

**Status: PLANNED**

Crates:
- `core`
- `recommendations`
- `database`

Objectives:
- Define user goal profiles.
- Support different AI workloads.
- Allow configurable priorities.
- Store preferences locally.
- Support multiple workload profiles.

Initial workload categories:
- General assistance.
- Coding.
- Reasoning.
- Research.
- Agent workflows.
- Multimodal workloads.

Users should be able to prioritize:
- Model quality.
- Inference speed.
- Memory efficiency.
- Context length.
- Reasoning capabilities.
- Licensing requirements.
- Local hardware constraints.

Completion criteria:
- Configurable local user profiles.
- Multiple workload configurations.
- Editable preferences.
- Persistent local storage.

---

# PHASE 9 — Personalized Recommendation Engine

**Status: PLANNED**

Crate: `recommendations`

Objectives:
- Compare newly discovered models with installed models.
- Identify meaningful capability improvements.
- Evaluate hardware compatibility.
- Consider available inference runtimes.
- Consider licensing.
- Consider user goals.
- Identify worthwhile upgrades.
- Identify models that are not worth adopting.
- Explain recommendation reasoning.

Recommendations must prioritize practical improvements rather than simply ranking models by popularity or benchmark scores.

Completion criteria:
- Personalized model rankings.
- Explainable recommendations.
- Confidence indicators.
- Existing-model comparisons.
- Actionable upgrade suggestions.

---

# PHASE 10 — Scheduled Monitoring

**Status: PLANNED**

Crate: `scheduler`

Objectives:
- Support on-demand discovery.
- Support weekly monitoring.
- Allow configurable monitoring intervals.
- Persist scheduling configuration.
- Deduplicate discovered releases.
- Handle retries and failures.
- Recover from missed executions.
- Maintain monitoring history.
- Generate local notifications.

Platform integrations:
- Windows Task Scheduler.
- Linux systemd or user-level scheduling.
- macOS launch agents.

Privacy requirements:
- Scheduled network access must be explicitly enabled.
- No background telemetry.
- No user-data uploads.
- Local evaluation remains available offline.

Completion criteria:
- Reliable scheduled execution.
- CLI scheduling controls.
- Persistent monitoring history.
- Configurable privacy controls.

---

# PHASE 11 — Reporting and Comparisons

**Status: PLANNED**

Crate: `reporting`

Objectives:
- Generate new model release summaries.
- Generate model comparison reports.
- Generate hardware compatibility reports.
- Present personalized recommendations.
- Track historical changes.
- Identify upgrade opportunities.
- Support structured output.

Output formats:
- Human-readable CLI reports.
- JSON.
- Exportable reports.

Completion criteria:
- Consistent reporting interface.
- Model comparisons.
- Compatibility summaries.
- Recommendation reports.
- Export functionality.

---

# PHASE 12 — Desktop Application

**Status: FUTURE**

Framework:
- Tauri.

Objectives:
- Reuse the Rust application core.
- Provide a hardware dashboard.
- Provide a model inventory interface.
- Display model discovery results.
- Display compatibility assessments.
- Present personalized recommendations.
- Provide configuration and privacy controls.
- Manage monitoring schedules.
- Support local notifications.

The CLI remains a supported application interface.

Completion criteria:
- Functional desktop application.
- Shared Rust business logic.
- Local-first operation.
- Consistent CLI and desktop functionality.

---

# PHASE 13 — Advanced Intelligence

**Status: FUTURE**

Potential capabilities:
- Local model benchmarking.
- Model performance history.
- Real-world workload evaluation.
- Model regression detection.
- Runtime optimization suggestions.
- Model replacement recommendations.
- Advanced agent evaluations.
- Multimodal model evaluations.
- Hardware-specific optimization analysis.

These capabilities build upon the compatibility and recommendation engines.

They should not introduce unnecessary complexity into the foundational architecture.

---

# Development Priorities

The recommended implementation order is:

1. Foundation and architecture.
2. Hardware profiling.
3. Local model inventory and runtime detection.
4. Local database and persistence.
5. Model discovery.
6. Model research and intelligence.
7. Model compatibility.
8. User goals and preferences.
9. Personalized recommendations.
10. Scheduled monitoring.
11. Reporting.
12. Desktop application.
13. Advanced intelligence.

Dependencies between crates may influence implementation details, but the overall product progression should remain consistent.

## Platform Strategy

Windows is the initial implementation and validation platform.

Linux and macOS hardware support will follow the establishment of reliable Windows functionality and the core model intelligence workflow.

The architecture should remain platform-independent wherever practical, using platform-specific providers behind common interfaces.

## Privacy Requirements

All phases must preserve the following principles:

- Hardware profiles remain local.
- Installed model inventories remain local.
- Runtime configurations remain local.
- User goals and preferences remain local.
- Compatibility calculations happen locally.
- Recommendations happen locally.
- Online discovery retrieves public information only.
- External discovery is explicitly initiated or enabled.
- No telemetry or analytics.
- No automatic cloud synchronization.
- No remote user profiling.

## Definition of Done

A phase or milestone is complete only when:

- Code is implemented.
- The workspace compiles.
- Relevant tests pass.
- Errors are handled appropriately.
- Privacy requirements are satisfied.
- Documentation is updated.
- Implementation status is reflected in `PROJECT_CONTEXT.md`.
- Outstanding limitations are documented.

Do not mark planned functionality as completed.

---

## Current Development Focus

**Current phase: PHASE 3 — Local Model Inventory and Runtime Detection**

The Windows hardware profiling implementation is substantially complete.

Ollama runtime detection and local model inventory are implemented and working, including compatibility with an Ollama instance running in Docker when its API is exposed through a local endpoint.

The immediate objective is to complete and validate local model and runtime inventory before moving into persistent storage and model intelligence.

The next major phase is local database integration, followed by online model discovery and research.

Advanced benchmarking, scheduled monitoring, and the desktop application remain future development goals.
