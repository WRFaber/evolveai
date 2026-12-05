
# Changelog

All notable project changes are recorded here.

The project is currently in early development.

## Unreleased

### Added

- Local hardware profiling.
- CPU, memory and operating system detection.
- Storage volume detection.
- GPU enumeration using wgpu.
- GPU vendor and device classification.
- Graphics backend reporting.
- GPU adapter deduplication across graphics backends.
- Windows DXGI dedicated VRAM detection.
- Structured GPU memory information.
- Hardware profile serialization.
- CLI hardware scan reporting.
- Hardware detection unit tests.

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
