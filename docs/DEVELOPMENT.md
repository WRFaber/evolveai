
# EvolveAI Development Guide

## 1. Development Environment

Primary environment:
- Windows
- PowerShell
- VS Code
- Rust
- Cargo

Rust edition: 2024.

## 2. Initial Setup

Clone the repository:

git clone https://github.com/WRFaber/evolveai.git

Enter the repository:

cd evolveai

Verify Rust:

rustc --version
cargo --version

## 3. Workspace Commands

Check the workspace:

cargo check --workspace

Build:

cargo build --workspace

Run tests:

cargo test --workspace

Format:

cargo fmt --all

Lint:

cargo clippy --workspace --all-targets --all-features

Run CLI help:

cargo run -p evolveai -- --help

Display application information:

cargo run -p evolveai -- info

Scan hardware:

cargo run -p evolveai -- scan

Discover models:

cargo run -p evolveai -- research

Generate recommendations:

cargo run -p evolveai -- recommend

## 4. Development Conventions

- Prefer small, focused modules.
- Keep public APIs documented.
- Use structured error handling.
- Avoid unnecessary dependencies.
- Prefer deterministic tests.
- Keep platform-specific functionality isolated.
- Do not introduce network dependencies into local-only crates.
- Avoid unnecessary breaking changes.
- Maintain backward compatibility where practical.

## 5. Implementation Workflow

For every feature:

1. Identify the responsible crate.
2. Inspect existing implementation.
3. Define the expected behavior.
4. Identify dependencies.
5. Implement the smallest useful increment.
6. Add tests.
7. Run cargo fmt.
8. Run cargo check.
9. Run cargo test.
10. Run clippy.
11. Update documentation.
12. Commit the completed milestone.

## 6. Git Workflow

Recommended branch naming:

feature/hardware-profiling
feature/model-discovery
feature/compatibility-engine
feature/recommendations

Use focused commits.

Examples:

feat: add local hardware profiling
feat: add Hugging Face discovery
feat: implement compatibility estimates
docs: update project architecture
fix: correct GPU memory detection

Do not commit secrets, API tokens, private model
information or personal configuration.

## 7. Testing Strategy

Unit tests:
Test individual functions and domain logic.

Integration tests:
Test interactions between crates.

Provider tests:
Use fixtures and mocked responses.

Privacy tests:
Verify local-only modules do not perform network access.

Platform tests:
Validate Windows, Linux and macOS behavior where
supported.

## 8. Documentation Requirements

After significant implementation:

- Update PROJECT_CONTEXT.md.
- Update PROJECT_ROADMAP.md.
- Update CHANGELOG.md.
- Record architectural changes in DECISIONS.md.

Document actual functionality, not planned functionality
as if it were complete.

## 9. AI-Assisted Development

Development may be assisted by ChatGPT or other AI
tools.

AI-generated code must be reviewed and tested locally.

The repository documentation is the source of truth.

Never assume an AI assistant remembers previous sessions.

Always begin resumed work by reading PROJECT_CONTEXT.md.
