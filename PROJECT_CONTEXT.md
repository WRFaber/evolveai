
# EvolveAI — Project Context

> Your local AI. Continuously evolving.

## 1. Project Identity

EvolveAI is a privacy-first, local AI intelligence and
improvement platform.

Its purpose is to continuously monitor the open-weight AI
ecosystem, evaluate new model releases against a user's
local hardware, existing models, inference runtimes, and
personal goals, and recommend meaningful improvements.

EvolveAI is not simply a model tracker or leaderboard.

It answers:

"What has changed in the open-weight AI ecosystem, what
can my hardware run, and would adopting it meaningfully
improve my local AI capabilities?"

## 2. Core Product Principles

1. Local-first architecture.
2. Privacy by design.
3. Offline functionality wherever possible.
4. No telemetry or analytics.
5. No transmission of user hardware information.
6. No transmission of installed model inventories.
7. No transmission of user goals or preferences.
8. Online discovery must be explicitly enabled or initiated.
9. All evaluation and personalization happens locally.
10. Recommendations must be explainable.
11. Modular Rust architecture.
12. Avoid unnecessary dependencies and complexity.

## 3. Technology Stack

Primary language:
- Rust

Workspace:
- Cargo workspace

CLI:
- clap

Future desktop application:
- Tauri

Future frontend:
- To be determined.

Local persistence:
- To be determined. Evaluate SQLite as the initial
  database option.

External model information:
- Hugging Face
- GitHub
- Other providers as justified.

Local inference integrations:
- Ollama
- llama.cpp
- LM Studio
- Additional runtimes as appropriate.

Primary development environment:
- Windows
- VS Code
- PowerShell

## 4. Repository Structure

The established local directory structure is:

apps/
  cli/

crates/
  core/
  hardware/
  discovery/
  research/
  recommendations/
  compatibility/
  model_manager/
  runtimes/
  scheduler/
  database/
  reporting/

providers/
  huggingface/
  github/
  ollama/

docs/

tests/
  fixtures/

Do not replace or simplify this structure without
discussing the architectural consequences first.

The directories represent the intended modular
architecture. Not all crates are implemented or
registered in Cargo.toml yet.

## 5. Crate Responsibilities

core:
Shared types, configuration, traits, errors and
application-level interfaces.

hardware:
Local CPU, GPU, RAM, storage and operating system
detection.

discovery:
Model release discovery and source coordination.

research:
Model metadata, specifications, benchmarks, licensing
and capability research.

recommendations:
Personalized model recommendations based on user goals.

compatibility:
Hardware, memory, quantization and runtime compatibility.

model_manager:
Local model inventory and lifecycle management.

runtimes:
Integration with local inference engines.

scheduler:
Scheduled and on-demand monitoring and task execution.

database:
Local metadata, configuration, history and evaluation
persistence.

reporting:
Release reports, comparisons and recommendation summaries.

providers/huggingface:
Hugging Face integration.

providers/github:
GitHub release and repository integration.

providers/ollama:
Local Ollama integration.

## 6. Product Capabilities

### Local Intelligence

- Hardware profiling.
- GPU detection.
- Local model inventory.
- Runtime discovery.
- Available resource assessment.
- Model compatibility analysis.
- Personalized recommendations.

### Model Intelligence

- Open-weight model discovery.
- Model architecture identification.
- Parameter and context information.
- Quantization availability.
- VRAM and RAM requirements.
- Benchmark and capability analysis.
- License identification.
- Release tracking.

### Continuous Monitoring

- On-demand model discovery.
- Weekly scheduled discovery.
- Configurable monitoring intervals.
- Release deduplication.
- Historical release tracking.
- Change detection.
- Local notifications and reports.

### Personalized Recommendations

Evaluate new releases against:
- Hardware capabilities.
- Available memory.
- Existing models.
- Inference runtimes.
- User-defined goals.
- Performance requirements.
- Model licensing.
- Practical upgrade benefits.

Recommendations must explain why a model is or is not
worth adopting.

## 7. Privacy Architecture

EvolveAI must never upload personal user data.

The following must remain local:
- Hardware profiles.
- GPU and CPU information.
- Installed model inventories.
- User goals.
- Preferences.
- Runtime configurations.
- Evaluation results.
- Recommendation history.

Online discovery retrieves public information only.

No telemetry, analytics, automatic cloud synchronization,
or remote user profiling.

Online operations must be separated from local evaluation.

Scheduled network discovery must be opt-in.

The application must remain useful without internet access
using locally cached information.

See docs/PRIVACY.md.


## 8. Current Implementation Status

### Completed

- Rust 2024 workspace established.
- Modular crate structure registered.
- CLI scaffold implemented.
- Shared core library implemented.
- Hardware profiling implemented.
- CPU identification and logical/physical core counts.
- Operating system and kernel information.
- Total and available system RAM.
- Storage volume identification and capacity.
- GPU enumeration using wgpu.
- GPU vendor and device identification.
- Integrated, discrete, virtual and CPU adapter classification.
- Graphics backend identification.
- GPU adapter deduplication across different backends.
- Windows DXGI dedicated VRAM detection.
- Conservative GPU-to-memory matching.
- Hardware profile serialization.
- CLI hardware reporting.
- Hardware unit tests.

### Platform support

Windows:
- CPU, memory, OS and storage detection.
- GPU enumeration.
- Dedicated VRAM detection through DXGI.

Linux:
- Hardware detection providers remain outstanding.

macOS:
- Hardware detection providers remain outstanding.
- Unified memory handling remains outstanding.

### Confirmed CLI commands

- evolveai info
- evolveai scan
- evolveai research
- evolveai recommend

The scan command now reports local hardware information,
including graphics adapters and dedicated VRAM where
reliable information is available.

### Remaining implementation

- Linux GPU and VRAM detection.
- macOS GPU and unified memory detection.
- Accelerator capability detection.
- Additional hardware validation.
- Hardware profile persistence.
- Local model inventory.
- Runtime discovery.
- Model compatibility analysis.
- Personalized recommendations.

## 9. Current Development Milestone

Milestone 2: Hardware Profiling.

Status: IN PROGRESS.

Completed functionality:
- CPU and system memory detection.
- Operating system detection.
- Storage detection.
- GPU enumeration.
- GPU vendor and device classification.
- Graphics backend identification.
- Windows dedicated VRAM detection.
- CLI hardware reporting.

Next outstanding tasks:
1. Validate hardware detection across additional Windows
   configurations.
2. Improve GPU identity matching for multi-GPU systems.
3. Investigate accelerator capabilities.
4. Implement Linux GPU and memory detection.
5. Implement macOS GPU and unified memory detection.
6. Complete hardware profile validation.

The next major development phase is local model and
runtime discovery, following completion of hardware
profiling.

Do not assume planned functionality is implemented.

## 10. Development Workflow

Development is performed collaboratively through ChatGPT
and local VS Code.

The developer manually copies complete files into the
repository and runs commands in PowerShell.

When implementing changes:

1. Inspect existing files before modifying them.
2. Provide exact file paths.
3. Provide complete file contents.
4. Identify Cargo.toml changes.
5. Explain new dependencies.
6. Provide exact build and test commands.
7. Resolve errors before continuing.
8. Update project documentation after milestones.
9. Preserve existing working functionality.
10. Avoid large untested changes.

Use incremental, independently testable milestones.

Never assume code has been implemented merely because
it appears in the roadmap.

## 11. AI Collaboration Instructions

Any AI assistant continuing this project must:

- Read this file first.
- Read the roadmap.
- Read the architecture documentation.
- Read the privacy requirements.
- Inspect the actual repository before proposing changes.
- Confirm the current implementation state.
- Avoid inventing files or completed features.
- Preserve the established directory structure.
- Explain architectural changes before implementing them.
- Prioritize correctness, maintainability and privacy.

Do not redesign the project from scratch.

Do not add unnecessary abstractions or dependencies.

Do not introduce cloud dependencies into the local core.

Do not transmit user environment information to external
services.

When uncertain, ask before making architectural changes.

## 12. Resuming Development

At the beginning of each new development session:

1. Read PROJECT_CONTEXT.md.
2. Read docs/PROJECT_ROADMAP.md.
3. Review docs/DECISIONS.md.
4. Inspect current Cargo workspace configuration.
5. Check the Git working tree and recent commits.
6. Identify the last completed milestone.
7. Confirm the next outstanding task.
8. Continue from the existing implementation.

After each significant milestone, update:
- PROJECT_CONTEXT.md
- PROJECT_ROADMAP.md
- CHANGELOG.md
- DECISIONS.md when applicable

## 13. Long-Term Vision

EvolveAI will eventually provide:

- A mature Rust CLI.
- A Tauri desktop application.
- Automated model release monitoring.
- Local model intelligence.
- Personalized model recommendations.
- Hardware-aware compatibility analysis.
- Historical performance and release tracking.
- A local model management system.
- A privacy-first AI improvement workflow.

The long-term goal is to help users continuously improve
their local AI environments without surrendering control
of their hardware information, preferences or data.
