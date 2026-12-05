
# EvolveAI Architecture

## 1. Architectural Philosophy

EvolveAI uses a modular Rust workspace.

Each crate owns a clearly defined capability.

The CLI and future desktop application are interfaces
to shared Rust functionality.

Local intelligence must not depend on online discovery.

External integrations must remain isolated from the
local evaluation engine.

## 2. High-Level Architecture

```text
                    USER
                     |
          +----------+----------+
          |                     |
       CLI App             Tauri App
          |                     |
          +----------+----------+
                     |
                 CORE API
                     |
      +--------------+--------------+
      |              |              |
   Hardware       Database       Model Manager
      |              |              |
      +--------------+--------------+
                     |
              Compatibility
                     |
              Recommendations
                     |
                 Reporting

              ONLINE BOUNDARY
                     |
                 Discovery
                     |
                 Research
                     |
          +----------+----------+
          |          |          |
       Hugging    GitHub     Other
       Face       Provider   Providers
```

## 3. Crate Responsibilities

### core

Owns:
- Shared domain types.
- Application configuration.
- Common errors.
- Shared interfaces.
- Version information.
- User preference definitions.

Must not:
- Perform network requests.
- Contain provider-specific implementations.
- Depend on desktop UI frameworks.

### hardware

Owns:
- CPU detection.
- GPU detection.
- RAM detection.
- Storage information.
- Operating system information.
- Hardware profile generation.

Must not:
- Upload hardware information.
- Require an internet connection.

### discovery

Owns:
- Release discovery coordination.
- Provider orchestration.
- Incremental discovery.
- Release deduplication.

Online access must be explicit.

### research

Owns:
- Model metadata enrichment.
- Architecture identification.
- Benchmark information.
- Licensing information.
- Capability analysis.
- Metadata provenance.

### compatibility

Owns:
- Model memory estimation.
- Hardware compatibility.
- Quantization evaluation.
- Runtime compatibility.
- Context-length considerations.

### recommendations

Owns:
- Goal-based model ranking.
- Upgrade opportunity evaluation.
- Model comparisons.
- Recommendation explanations.

### model_manager

Owns:
- Local model inventory.
- Model metadata association.
- Model lifecycle information.
- Local model organization.

Avoid destructive operations without explicit user approval.

### runtimes

Owns:
- Local inference runtime integrations.
- Runtime capability detection.
- Runtime availability.
- Runtime configuration inspection.

### scheduler

Owns:
- Monitoring schedules.
- Task execution coordination.
- Execution history.
- Retry policies.
- Missed-run recovery.

The scheduler must distinguish local tasks from
network-enabled discovery tasks.

### database

Owns:
- SQLite or selected persistence engine.
- Schema migrations.
- Local data access.
- Historical records.
- Data retention.

### reporting

Owns:
- Report generation.
- Comparisons.
- JSON exports.
- Human-readable summaries.

## 4. Provider Separation

Providers are integrations, not the core intelligence.

Initial providers:

providers/huggingface
providers/github
providers/ollama

Hugging Face:
Public model repositories and metadata.

GitHub:
Public releases, repository information and metadata.

Ollama:
Local runtime and installed model information.

Provider implementations must not directly modify
the hardware profile or user preference database.

## 5. Dependency Principles

Preferred dependency direction:

- CLI depends on application-facing crates.
- Desktop application depends on shared Rust APIs.
- Hardware provides structured hardware profiles.
- Model manager provides local model inventory.
- Compatibility consumes hardware and model profiles.
- Recommendations consumes compatibility results,
  research data and local preferences.
- Discovery retrieves public information.
- Research enriches discovered model metadata.
- Database provides persistence interfaces.

Avoid circular dependencies.

Avoid making core depend on discovery.

Avoid making compatibility perform network requests.

Avoid provider-specific logic inside recommendation code.

## 6. Shared Data Models

Plan for standardized domain types:

HardwareProfile
GpuProfile
CpuProfile
MemoryProfile
StorageProfile

ModelProfile
ModelRelease
ModelArchitecture
ModelQuantization
ModelLicense
ModelBenchmark

RuntimeProfile
InstalledModel

CompatibilityResult
Recommendation
UserGoalProfile
DiscoveryResult
MonitoringSchedule

All domain types should be reusable by the CLI and
future Tauri application.

## 7. Execution Modes

### Offline mode

Uses:
- Hardware detection.
- Local model inventory.
- Local database.
- Cached metadata.
- Compatibility engine.
- Recommendation engine.

No network access.

### On-demand discovery

The user explicitly requests online discovery.

Only public model information is retrieved.

No personal environment information is transmitted.

### Scheduled discovery

The user explicitly enables scheduled online checks.

Discovery runs through the scheduler.

Results are saved locally and evaluated locally.

### Manual evaluation

The user can evaluate cached or imported model
metadata without internet access.

## 8. Desktop Strategy

Use Tauri for the future desktop application.

Rust remains responsible for business logic.

The desktop frontend must not reimplement hardware
detection, compatibility or recommendation logic.

Keep CLI and desktop application functionality aligned.

## 9. Architectural Change Policy

Significant changes must be recorded in DECISIONS.md.

Before introducing a dependency:
- Explain why it is needed.
- Consider alternatives.
- Evaluate maintenance requirements.
- Evaluate privacy implications.
- Evaluate platform support.

Prefer simple, testable implementations.
