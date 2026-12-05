
# EvolveAI Development Roadmap

## Product Goal

Build a privacy-first local AI intelligence platform
that continuously evaluates new open-weight models
against local hardware, existing models and user goals.

---

## PHASE 1 — Foundation and Architecture

Status: IN PROGRESS

Objectives:
- Establish Cargo workspace.
- Establish modular crate structure.
- Define crate responsibilities.
- Establish privacy boundaries.
- Establish documentation.
- Establish shared application configuration.
- Establish error handling conventions.
- Establish testing conventions.

Completion criteria:
- All registered workspace crates compile.
- CLI builds and runs.
- Shared core library is functional.
- Architecture documentation is current.
- Privacy requirements are documented.


## PHASE 2 — Hardware Profiling

Status: IN PROGRESS

Crate: hardware

### Implemented

- Operating system detection.
- CPU identification.
- Logical and physical core counts.
- Total system RAM.
- Available system RAM.
- Storage identification and available space.
- GPU vendor identification.
- GPU model identification.
- GPU device classification.
- Graphics backend identification.
- GPU adapter deduplication across backends.
- Windows dedicated VRAM detection using DXGI.
- CLI hardware reporting.
- Hardware profile serialization.
- Unit tests.

### Outstanding

- Linux GPU and VRAM detection.
- macOS GPU and unified memory detection.
- Accelerator capability detection.
- Improved GPU identity matching.
- Additional cross-platform validation.

Platform priorities:

1. Windows
2. Linux
3. macOS

GPU priorities:

1. NVIDIA
2. AMD
3. Intel

Completion criteria:

- Structured hardware profile.
- CLI hardware report.
- Unit tests.
- Graceful handling of unavailable information.
- Verified offline operation.
- Cross-platform hardware detection.


## PHASE 3 — Local Model and Runtime Discovery

Crates:
- model_manager
- runtimes

Objectives:
- Detect locally installed models.
- Identify model formats.
- Identify quantization levels.
- Detect Ollama installations.
- Identify locally available runtimes.
- Collect model metadata.
- Identify model storage locations.
- Avoid modifying user installations.

Completion criteria:
- Local model inventory.
- Runtime inventory.
- Local-only scanning.
- No destructive operations.

## PHASE 4 — Local Database

Crate: database

Objectives:
- Select and implement local persistence.
- Store hardware profiles.
- Store model metadata.
- Store release history.
- Store user preferences.
- Store evaluation results.
- Support schema migrations.
- Support backup and recovery.

Initial database candidate:
SQLite.

Completion criteria:
- Persistent local database.
- Schema migrations.
- Database tests.
- No external database requirement.

## PHASE 5 — Model Discovery

Crate: discovery

Providers:
- Hugging Face
- GitHub

Objectives:
- Search public model releases.
- Identify new repositories.
- Detect updated model versions.
- Track release dates.
- Deduplicate discoveries.
- Collect source references.
- Cache metadata locally.
- Support incremental discovery.

Privacy:
- Explicitly initiated online discovery.
- No user hardware or model inventory transmission.
- No personal preferences in requests.

Completion criteria:
- On-demand discovery.
- Local metadata cache.
- Duplicate detection.
- Offline operation using cached results.

## PHASE 6 — Model Research and Intelligence

Crate: research

Objectives:
- Extract architecture information.
- Identify parameter counts.
- Identify supported context lengths.
- Identify available quantizations.
- Identify license terms.
- Collect benchmark results.
- Identify model capabilities.
- Identify supported modalities.
- Assess source reliability.
- Record metadata provenance.

Completion criteria:
- Standardized model profile.
- Source tracking.
- Missing-data handling.
- Confidence and evidence tracking.

## PHASE 7 — Compatibility Engine

Crate: compatibility

Objectives:
- Estimate model memory requirements.
- Evaluate VRAM requirements.
- Evaluate system RAM requirements.
- Account for quantization.
- Account for context length.
- Evaluate inference runtime support.
- Identify potential CPU offloading.
- Estimate practical performance constraints.

Important:
Distinguish between:
- Technically compatible.
- Likely usable.
- Recommended for the user's workload.

Completion criteria:
- Explainable compatibility assessment.
- Hardware-aware evaluation.
- Tested estimates.
- No unsupported guarantees.

## PHASE 8 — User Goals and Preferences

Crate: core / recommendations

Objectives:
- Define user goal profiles.
- Support coding workloads.
- Support reasoning workloads.
- Support general assistance.
- Support research workloads.
- Support agent workflows.
- Support multimodal workloads.
- Allow custom priorities.
- Store all preferences locally.

Completion criteria:
- Configurable local user profile.
- Multiple workload profiles.
- Editable preferences.

## PHASE 9 — Recommendation Engine

Crate: recommendations

Objectives:
- Compare new releases with installed models.
- Evaluate capability improvements.
- Evaluate hardware compatibility.
- Consider runtime availability.
- Consider licensing.
- Consider user goals.
- Identify worthwhile upgrades.
- Identify models to ignore.
- Explain recommendation reasoning.

Completion criteria:
- Personalized rankings.
- Explainable recommendations.
- Confidence indicators.
- Comparison against current setup.

## PHASE 10 — Scheduled Monitoring

Crate: scheduler

Objectives:
- On-demand checks.
- Weekly scheduled checks.
- Configurable intervals.
- Persistent scheduling configuration.
- Release deduplication.
- Retry and error handling.
- Missed-run recovery.
- Local notifications.
- Monitoring history.

Platform integration:
- Windows Task Scheduler.
- Linux systemd or user-level scheduling.
- macOS launch agents.

Privacy:
- Scheduled network access must be explicitly enabled.
- No background telemetry.
- No user-data uploads.

Completion criteria:
- Reliable scheduled execution.
- CLI scheduling controls.
- Persistent monitoring history.
- Offline evaluation remains available.

## PHASE 11 — Reporting

Crate: reporting

Objectives:
- New release summaries.
- Model comparison reports.
- Hardware compatibility reports.
- Personalized recommendations.
- Historical change reports.
- Upgrade opportunity summaries.

Completion criteria:
- Human-readable reports.
- Structured JSON output.
- Export functionality.

## PHASE 12 — Desktop Application

Framework:
Tauri

Objectives:
- Reuse Rust core.
- Hardware dashboard.
- Model inventory interface.
- Release monitoring dashboard.
- Recommendation interface.
- Configuration and privacy controls.
- Monitoring schedule management.
- Notifications.

Completion criteria:
- Desktop application.
- Shared Rust business logic.
- CLI remains functional.

## PHASE 13 — Advanced Intelligence

Future capabilities:
- Local benchmarking.
- Model performance history.
- Real-world workload evaluation.
- Model regression detection.
- Runtime optimization suggestions.
- Model replacement recommendations.
- Advanced agent and multimodal evaluations.

---

## Development Priorities

The recommended implementation order is:

1. Foundation.
2. Hardware profiling.
3. Local model discovery.
4. Local database.
5. Online release discovery.
6. Model research.
7. Compatibility engine.
8. User goals.
9. Recommendations.
10. Scheduler.
11. Reporting.
12. Desktop application.

Dependencies between crates should determine the final
implementation order.

Do not implement future phases prematurely.

---

## Definition of Done

A milestone is complete only when:

- Code is implemented.
- Workspace compiles.
- Relevant tests pass.
- Errors are handled.
- Privacy requirements are satisfied.
- Documentation is updated.
- Implementation status is reflected in PROJECT_CONTEXT.md.
