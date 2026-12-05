
# EvolveAI Architectural Decision Records

This document records important architectural decisions.

New decisions should include:
- Date
- Decision
- Reasoning
- Alternatives considered
- Consequences

---

## ADR-001: Rust as Primary Language

Status: Accepted

Decision:
Use Rust as the primary language for EvolveAI.

Reasoning:
- Performance.
- Memory safety.
- Cross-platform support.
- Strong systems programming ecosystem.
- Shared business logic across CLI and desktop.

Future desktop application:
Tauri.

---

## ADR-002: Modular Cargo Workspace

Status: Accepted

Decision:
Use independently maintained Rust crates for major
application capabilities.

Reasoning:
- Separation of responsibilities.
- Testability.
- Reusability.
- Maintainability.
- Shared functionality.

The existing directory structure should be preserved.

---

## ADR-003: Local-First Privacy Architecture

Status: Accepted

Decision:
All personal environment information and personalized
evaluation must remain local.

Reasoning:
User privacy and control are foundational product
requirements.

Online discovery may retrieve public information but
must never transmit personal user data.

---

## ADR-004: Separate Discovery from Evaluation

Status: Accepted

Decision:
Online discovery and local model evaluation must be
independent capabilities.

Reasoning:
The application must remain useful offline.

Consequences:
- Discovery can be unavailable without breaking
  compatibility analysis.
- Cached metadata can be evaluated locally.
- Personal recommendations remain local.

---

## ADR-005: CLI Before Desktop

Status: Accepted

Decision:
Develop the CLI before the Tauri desktop application.

Reasoning:
- Faster iteration.
- Easier testing.
- Less UI complexity.
- Shared core functionality can mature first.

---

## ADR-006: Scheduled and On-Demand Monitoring

Status: Accepted

Decision:
Support both manual model discovery and configurable
scheduled discovery.

Reasoning:
The product should continuously identify meaningful
changes in the open-weight ecosystem.

Scheduled network discovery must be opt-in.

---

## ADR-007: Local Persistence

Status: Proposed

Decision:
Evaluate SQLite as the initial local database.

Reasoning:
- Embedded database.
- No server requirement.
- Suitable for local history and metadata.
- Works offline.

Final selection should be confirmed before implementation.

---

## ADR-008: Tauri Desktop Application

Status: Accepted

Decision:
Use Tauri for the future desktop application.

Reasoning:
Reuse Rust functionality while providing a native
desktop experience.

The desktop application must not duplicate business logic.

---

## ADR-009: Modular GPU Detection and VRAM Reporting

Date: 2026-12-04

Status: Accepted

Decision:

Use wgpu for graphics adapter enumeration and platform-specific
providers for GPU memory detection.

Windows dedicated VRAM detection uses DXGI.

Reasoning:

- Cross-platform graphics adapter enumeration.
- Avoid dependence on a single GPU manufacturer.
- Access to native Windows dedicated video memory information.
- Separation of adapter enumeration and memory detection.
- Graceful handling of unavailable hardware information.

Consequences:

- GPU enumeration remains independent of VRAM detection.
- Dedicated VRAM is represented as optional information.
- Shared system memory must not be treated as dedicated VRAM.
- Duplicate backend representations should not inflate
  physical GPU counts.
- Ambiguous GPU-to-memory matches must remain unresolved.
- Linux and macOS require additional detection providers.

## Future Decisions

Record future decisions here rather than allowing
important architectural choices to disappear into
conversation history.
