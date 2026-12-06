EvolveAI Architecture
1. Overview

EvolveAI uses a modular Rust workspace.

The CLI is the initial application interface. A future Tauri desktop application will reuse the same Rust functionality.

The architecture separates:

Local hardware and runtime detection.
Local model inventory.
Public model discovery.
Model research.
Compatibility evaluation.
User preferences and recommendations.

Online discovery must remain separate from local evaluation.

2. Workspace Structure
text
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


Preserve this structure. Not every crate needs additional abstractions or functionality before the MVP.

3. Crate Responsibilities
Crate	Responsibility
core	Shared types, configuration and errors
hardware	Local hardware detection
discovery	Public model discovery
research	Model metadata and intelligence
compatibility	Hardware and runtime compatibility
recommendations	Goal-based model evaluation
model_manager	Installed model inventory
runtimes	Local inference runtime integration
scheduler	Future scheduled operations
database	Future expanded local persistence
reporting	Reports and structured output

Providers:

huggingface: Public Hugging Face information.
github: Public GitHub information.
ollama: Local Ollama integration.
4. Data Flow

The intended MVP workflow:

text
Public Model Sources
        |
    Discovery
        |
     Research
        |
        +----------------+
        |                |
   Hardware Profile  Installed Models
        |                |
        +-------+--------+
                |
          Compatibility
                |
         User Preferences
                |
         Recommendations
                |
               CLI


Public information is retrieved externally. Hardware assessment, compatibility calculations and personalized recommendations remain local.

5. Dependency Principles
Keep shared domain types in core.
Keep provider-specific logic in provider crates.
Keep network operations out of hardware and compatibility.
Keep recommendations independent of provider implementations.
Avoid circular dependencies.
Avoid unnecessary persistence abstractions.
Prefer direct, testable interfaces.

The CLI coordinates application functionality rather than duplicating business logic.

6. Persistence Strategy

A minimal database foundation exists.

Expanded persistence is deferred until required by actual functionality.

For the MVP:

Prefer in-memory model processing.
Use simple local configuration for user preferences.
Avoid extensive database repositories.
Do not introduce historical tracking prematurely.

The existing database crate and schema should be preserved.

7. Execution Modes

Local operations

Hardware scanning.
Runtime detection.
Installed model inventory.
Compatibility evaluation.
Recommendations.

On-demand discovery

Explicitly initiated by the user.
Retrieves public model information only.
Does not transmit personal environment information.

Future scheduled discovery

Disabled by default.
Requires explicit authorization.
8. Future Desktop Application

Tauri is the intended desktop framework.

The desktop application must reuse Rust functionality rather than reimplement hardware detection, compatibility or recommendation logic.

Desktop development follows the working CLI MVP.

9. Architectural Change Policy

Before introducing significant dependencies or abstractions:

Explain the requirement.
Consider simpler alternatives.
Assess maintenance and privacy implications.
Record significant decisions in DECISIONS.md.

Prefer the smallest implementation that solves the current problem.