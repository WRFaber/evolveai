EvolveAI Architectural Decisions

This document records accepted and proposed architectural decisions.

ADR-001: Rust

Status: Accepted

Rust is the primary language for performance, memory safety and cross-platform support.

Tauri is the intended future desktop framework.

ADR-002: Modular Cargo Workspace

Status: Accepted

Major capabilities are separated into Rust crates.

Preserve the existing workspace structure and responsibilities.

ADR-003: Local-First Privacy

Status: Accepted

Hardware information, installed models, preferences and personalized evaluation must remain local.

External services may provide public model information only.

ADR-004: Separate Discovery from Evaluation

Status: Accepted

Online discovery must remain independent of local hardware assessment, compatibility and recommendations.

This allows local functionality to operate without internet access.

ADR-005: CLI Before Desktop

Status: Accepted

Develop and validate the Rust CLI before introducing the Tauri desktop application.

ADR-006: Opt-In Monitoring

Status: Accepted

On-demand discovery and future scheduled discovery are supported product objectives.

Scheduled network access must be explicitly enabled.

ADR-007: SQLite and Local Persistence

Status: Proposed

SQLite was selected as the initial database candidate.

A minimal database foundation has been implemented and tested.

Expanded persistence is deferred until required by MVP functionality.

Do not introduce unnecessary database abstractions or historical tracking prematurely.

ADR-008: Tauri Desktop Application

Status: Accepted

Use Tauri for the future desktop application.

Reuse existing Rust business logic.

ADR-009: GPU Detection and VRAM Reporting

Date: 2026-12-04

Status: Accepted

Use wgpu for graphics adapter enumeration and platform-specific APIs for memory detection.

Windows dedicated VRAM detection uses DXGI.

Important constraints:

Do not treat shared system memory as dedicated VRAM.
Represent unavailable information explicitly.
Avoid ambiguous GPU-to-memory assignments.
Deduplicate physical GPUs across graphics backends.
ADR-010: MVP-First Development Strategy

Date: 2026-12-05

Status: Accepted

Prioritize delivering the model intelligence and recommendation workflow over expanding infrastructure.

Implementation sequence:

Model discovery.
Model research.
Hardware compatibility.
User goals and preferences.
Personalized recommendations.

Reasoning:

EvolveAI's primary value is helping users discover and evaluate meaningful improvements to their local AI environment.

Expanded database functionality, scheduling, reporting and desktop development do not need to precede this capability.

Consequences:

Preserve the existing database foundation.
Prefer in-memory processing where sufficient.
Use simple local configuration for preferences.
Defer extensive persistence until needed.
Avoid unnecessary dependencies and abstractions.
Future Decisions

Record significant architectural changes here, including the date, status, reasoning and consequences.