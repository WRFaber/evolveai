EvolveAI Changelog

All notable project changes are recorded here.

Unreleased
Added
Windows-first hardware profiling.
CPU, RAM and storage detection.
GPU enumeration and classification using wgpu.
Windows dedicated VRAM detection using DXGI.
GPU deduplication and conservative memory matching.
Structured hardware profiles and CLI reporting.
Local Ollama runtime detection.
Configurable local Ollama endpoint.
Windows Ollama executable detection.
Local model inventory through /api/tags.
Model metadata extraction, including format, family, parameter size and quantization.
Human-readable model size formatting.
Initial local database schema and initialization.
Database schema version handling.
Hardware, database and runtime tests.
Ollama HTTP integration tests.
Architecture
Established Rust 2024 workspace.
Established modular crate structure.
Added shared core library.
Established CLI-first development.
Established local-first privacy architecture.
Established provider separation.
Established Windows-first implementation strategy.
Security and Privacy
Restricted Ollama endpoints to localhost and loopback addresses.
Rejected endpoint credentials, query parameters and fragments.
Kept hardware profiling and model inventory local.
No automatic model downloads, installations or deletions.
No telemetry or user-data uploads.
Development Direction
Prioritized model discovery, research, compatibility and user preferences.
Deferred expanded database functionality.
Deferred scheduled monitoring and historical tracking.
Deferred advanced reporting and desktop development.
Established the MVP-first implementation sequence.
Upcoming
Hugging Face model discovery.
GitHub model information integration.
Model metadata enrichment.
Licensing and benchmark research.
Hardware compatibility evaluation.
User goals and preferences.
Personalized model recommendations.

These items are planned and are not yet implemented.