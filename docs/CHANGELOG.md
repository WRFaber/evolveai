
# Changelog

All notable project changes are recorded here.

The project is currently in early development.

## Unreleased

### Added

- Windows-first local hardware profiling, including CPU, memory, storage and GPU information.
- GPU adapter classification and VRAM reporting where available.
- Local Ollama runtime detection through its version API.
- Local Ollama executable detection on Windows and through system PATH.
- Configurable Ollama API endpoint.
- Local model inventory using the Ollama /api/tags endpoint.
- Model metadata extraction, including format, family, parameter size and quantization.
- Human-readable model size formatting.
- HTTP integration tests covering model inventory, empty inventories, unsuccessful responses and invalid JSON.

### Technical

- Added wgpu for cross-platform graphics adapter enumeration.
- Added Windows DXGI support for dedicated VRAM detection.
- Preserved local-only hardware detection.
- Added conservative GPU identity matching to avoid
  assigning ambiguous VRAM information.


### Established
- Rust workspace foundation.
- Rust 2024 edition.
- CLI application scaffold.
- Shared evolveai-core library.
- clap command structure.
- Initial application metadata.
- CLI commands: info, scan, research, recommend.
- Initial modular crate directory structure.
- Privacy-first product direction.
- Long-term Tauri desktop direction.
- Project documentation and handoff structure.

### Planned
- Complete workspace registration.
- Offline hardware profiling.
- Local model inventory.
- Local database.
- Online model discovery.
- Model research.
- Compatibility analysis.
- Personalized recommendations.
- Scheduled monitoring.
- Reporting.
