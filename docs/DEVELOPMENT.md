EvolveAI Development Guide
1. Environment
Windows
PowerShell
VS Code
Rust 2024
Cargo
2. Build and Test

From the repository root:

powershell
cargo check --workspace
cargo build --workspace
cargo test --workspace
cargo fmt --all
cargo clippy --workspace --all-targets --all-features

3. CLI Commands
powershell
cargo run -p evolveai -- --help
cargo run -p evolveai -- info
cargo run -p evolveai -- scan
cargo run -p evolveai -- models


Research and recommendation commands are under development.

4. Development Priorities

The immediate MVP priorities are:

Model discovery.
Model research.
Hardware compatibility.
User goals and preferences.
Personalized recommendations.

Avoid expanding database functionality, scheduled monitoring, reporting or desktop features until the core MVP workflow works.

5. Implementation Workflow

For each milestone:

Inspect existing code.
Identify the responsible crate.
Define the smallest useful implementation.
Add relevant tests.
Run formatting and workspace checks.
Run workspace tests.
Review privacy implications.
Update documentation.
6. Coding Conventions
Prefer small, focused modules.
Use structured error handling.
Document public APIs.
Avoid unnecessary dependencies.
Keep platform-specific functionality isolated.
Use deterministic tests.
Preserve existing crate responsibilities.
Avoid premature abstractions.
7. Privacy Requirements
Never transmit hardware profiles.
Never transmit installed model inventories.
Never transmit user preferences.
Retrieve public information only.
Require explicit user action for online discovery.
Keep evaluation and recommendations local.
8. Git Workflow

Use focused commits.

Examples:

text
feat: implement Hugging Face discovery
feat: normalize model metadata
feat: add hardware compatibility evaluation
feat: introduce user goal profiles
feat: implement personalized recommendations
docs: update MVP roadmap


Before committing:

powershell
git status
cargo fmt --all
cargo test --workspace


Never commit API tokens, secrets or personal configuration.

9. Documentation

After significant milestones, update:

PROJECT_CONTEXT.md
docs/PROJECT_ROADMAP.md
docs/CHANGELOG.md

Update docs/DECISIONS.md when architectural decisions change.

Documentation must describe implemented functionality accurately.