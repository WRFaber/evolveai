EvolveAI

Your local AI. Continuously evolving.
![alt text](image-1.png)

EvolveAI is a privacy-first local AI intelligence platform that helps users discover, evaluate and improve their local open-weight AI environment.

It aims to answer:

What new open-weight models are available?
Which models can my hardware realistically run?
How do they compare with my existing models?
Would upgrading meaningfully improve my local AI capabilities?
Core Features
Implemented
Windows hardware profiling.
CPU, RAM, storage and GPU detection.
Dedicated GPU memory detection where available.
Local Ollama runtime detection.
Installed Ollama model inventory.
Model metadata extraction.
In Development
Public model discovery.
Model research and metadata enrichment.
Hardware compatibility analysis.
User goals and preferences.
Personalized recommendations.
Technology
Rust 2024
Cargo workspace
clap
Tokio
reqwest
serde
wgpu
sysinfo

Initial development platform: Windows.

Future desktop application: Tauri.

Privacy

EvolveAI is local-first.

No telemetry or analytics.
No uploading hardware information.
No uploading installed model inventories.
No uploading user preferences.
Online discovery retrieves public information only.
Compatibility and recommendations happen locally.
Getting Started

Requirements:

Rust toolchain
Cargo
Windows development environment

Build:

powershell
cargo build --workspace


Run tests:

powershell
cargo test --workspace


Display help:

powershell
cargo run -p evolveai -- --help


Inspect hardware:

powershell
cargo run -p evolveai -- info
cargo run -p evolveai -- scan


Inspect installed models:

powershell
cargo run -p evolveai -- models

Development Roadmap
Foundation and architecture.
Hardware profiling.
Local model inventory and runtime detection.
Minimal database foundation.
Model discovery.
Model research and intelligence.
Hardware compatibility.
User goals and preferences.
Personalized recommendations.
Scheduled monitoring.
Reporting.
Desktop application.
Advanced intelligence.

The immediate focus is phases 5–8, followed by personalized recommendations.

See docs/PROJECT_ROADMAP.md.

License

Project licensing will be documented when finalized.