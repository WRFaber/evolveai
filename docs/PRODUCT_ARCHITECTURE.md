EvolveAI — Product Architecture Specification

Status: Proposed architectural baseline
Development priority: Desktop-first foundation
Primary implementation language: Rust
Primary runtime: Local
Primary audience: Individual developers and technical users

1. Product Definition

EvolveAI is a privacy-first, locally operated AI development environment designed to help individuals understand, operate, and progressively improve their personal AI environment.

Its primary purpose is to provide capable, transparent and controllable AI assistance, particularly for developers who want to remain in control of their engineering work.

EvolveAI is not primarily an autonomous coding agent. It is an intelligent development assistant and environment management platform.

Its defining capabilities are:

Understanding the user's hardware, software and AI environment.
Managing and evaluating local inference models.
Providing intelligent assistance through chat and development tools.
Exposing reusable functionality through a shared capability architecture.
Providing transparent, customizable context management.
Identifying meaningful opportunities to improve the user's environment.
Allowing users to approve, execute and validate improvements.
2. Product Pillars
2.1 Environment Intelligence

Maintain an understanding of the user's local computing environment.

Information sources include:

CPU, GPU, memory and storage.
Installed inference runtimes.
Runtime versions and configurations.
Installed local models and their characteristics.
Available models and new releases.
Development tools, languages and frameworks.
Relevant software versions.
User preferences and explicitly retained project knowledge.

The system should distinguish between observed facts, inferred information and information that may be outdated.

2.2 Developer Assistance

Provide a capable local AI assistant that helps developers:

Understand existing code.
Investigate errors.
Review implementations.
Evaluate architecture.
Research technologies.
Understand unfamiliar projects.
Generate code when requested.
Propose and review modifications.

The developer remains responsible for engineering decisions.

File modifications, consequential tool execution and environment changes require appropriate authorization.

2.3 Context Engineering

Context is a first-class application subsystem.

Users must be able to inspect and control what information reaches their selected model.

Capabilities include:

Conversation inclusion and exclusion.
Individual message removal from active context.
Attachment management.
Attachment prioritization.
Context inspection.
Token estimation and accounting.
Model-specific context budgeting.
Context presets.
Session snapshots.
Clean-session regeneration.
Retention of selected knowledge across conversations.

Conversation history and active model context are separate concepts.

Removing something from active context must not automatically destroy its historical record.

2.4 Controlled Self-Improvement

EvolveAI should continuously evaluate whether its environment is suitable for the user's actual needs.

The improvement lifecycle:

Observe the environment.
Identify user requirements and constraints.
Evaluate available alternatives.
Identify meaningful improvements.
Present recommendations and tradeoffs.
Obtain authorization where required.
Execute approved changes.
Validate outcomes.
Update environmental knowledge.

Improvement must be justified by user benefit rather than novelty.

3. Application Surfaces

EvolveAI supports three client interfaces.

Desktop Application

The primary control center.

Responsibilities:

Conversations.
Dashboard and hardware information.
Model inventory and discovery.
Recommendations.
Context Studio.
Environment management.
Settings and permissions.
Improvement history.

Technology: Tauri 2, React, TypeScript and Rust.

VS Code Extension

Developer assistance directly within the editor.

Responsibilities:

Project-aware conversations.
Selected-code explanations.
File and workspace context.
Debugging assistance.
Code review.
Explicitly requested code generation.
Context inspection.
Controlled capability execution.
IntelliJ Plugin

Equivalent core functionality integrated into the JetBrains development environment.

CLI

The existing CLI remains supported.

It is also an important integration and regression-testing client for shared application functionality.

All clients should reuse the same domain services, capability definitions and user configuration.

4. Backend Architecture

The existing Rust workspace remains the foundation.

Logical architecture:

Client Applications ↓ Application Service Layer ↓ Shared Domain Services ↓ Existing Rust Crates and Provider Integrations ↓ Local Runtime, Hardware and Persistence

The application service layer provides stable, client-independent operations.

It should not duplicate existing domain logic.

Existing crates to preserve and reuse
agent
capabilities
llm
provider-ollama
hardware
model-manager
discovery
compatibility
recommendations
research
runtimes
database
core

Actual crate names and responsibilities must be verified against the repository before implementation.

Potential future domain boundaries
Context management.
Environment intelligence.
Improvement evaluation and execution.

These should be introduced only where existing crates cannot reasonably own the responsibility.

5. Capability Architecture

The existing capabilities crate is a central architectural component.

It provides a shared registry, dispatcher and handlers.

Capabilities represent reusable operations that can be invoked by:

The EvolveAI agent.
Desktop application services.
IDE integrations.
CLI commands.
Compatible external clients through MCP.

The capability architecture should support:

Stable capability identifiers.
Input and output schemas.
Descriptions and usage guidance.
Capability discovery.
Input validation.
Permission evaluation.
Execution and error reporting.
Execution provenance.
Timeouts and cancellation where appropriate.

Capabilities should remain independent of any particular client interface.

MCP integration

MCP provides interoperability with external AI clients and tools.

EvolveAI should retain its native capability registry and dispatcher as the authoritative execution layer.

MCP adapters should expose approved capabilities without duplicating handlers or bypassing permission checks.

Internal agent tool calling should continue to work without requiring MCP.

6. Context Architecture

Context management is independent of the chat presentation layer.

Conceptual components:

Context Source Registry.
Conversation History Manager.
Attachment Manager.
Context Selection Engine.
Context Prioritization Engine.
Token Estimation Service.
Context Budget Manager.
Context Assembly Engine.
Session Snapshot Manager.
Context Manifest and Inspection.

Every model request should be assembled from an explicit context specification.

The assembled context should have an inspectable manifest identifying included sources, exclusions, priorities and estimated token contributions.

Clean-session regeneration should preserve the original conversation and create a new session using user-approved retained information.

Context handling should support different model tokenizers and context-window constraints.

7. Environment Intelligence

Environment intelligence maintains a current understanding of the user's local AI and development environment.

It should combine information from existing hardware detection, runtime discovery, installed model inventory, public discovery and software version detection.

Information should have:

Source.
Observation timestamp.
Confidence or verification status.
Relevant version information.
Refresh requirements.

Public model discovery through sources such as Hugging Face and DuckDuckGo is permitted when requested or configured.

External requests should be transparent. Private conversations, project files and local context must not be sent to public discovery services by default.

8. Improvement Architecture

Improvement is separated into three responsibilities:

Observation: Understand current conditions.

Evaluation: Determine whether an alternative offers meaningful benefits.

Execution: Implement approved changes and validate results.

Recommendations should communicate:

The current condition.
The proposed improvement.
Why it is relevant.
Expected benefits.
Compatibility.
Resource requirements.
Risks and tradeoffs.
Whether user approval is required.

Application source-code modification is not an autonomous self-improvement operation.

9. Privacy and Permissions

Local-first operation is the default.

Users retain control over:

Model execution.
Conversation retention.
Context selection.
Project access.
File access.
Capability permissions.
External network access.
Environment modifications.

Capabilities should declare their operational requirements and permission implications.

The system should distinguish read-only operations from operations that modify files, software, models or system configuration.

Network access should be explicit and appropriately scoped.

10. Persistence

SQLite remains the primary local persistence mechanism.

Existing schema and hardware profile functionality should be preserved.

Future persistence requirements may include:

Environment snapshots.
Conversations and session metadata.
Context specifications and manifests.
Attachment metadata.
User preferences.
Project knowledge.
Capability execution history.
Improvement recommendations.
Approval and validation records.

Schema migrations must preserve existing data.

11. Development Principles
Inspect before modifying.
Reuse existing Rust functionality.
Preserve CLI functionality.
Avoid duplicate implementations.
Keep application services independent of client UI.
Keep capability handlers independent of MCP.
Make context construction inspectable.
Require appropriate authorization for consequential actions.
Avoid speculative infrastructure.
Implement complete, compilable changes.
Test meaningful integrations.
Never claim successful verification without actually performing it.
12. Development Roadmap
Phase 1 — Desktop Foundation

Tauri 2, React, TypeScript, shared application services, existing SQLite integration and functional hardware dashboard.

Phase 2 — Context Foundation

Context specification, conversation selection, attachment management, token accounting, context inspection and clean-session regeneration.

Phase 3 — Developer Assistance

Desktop chat integration, project awareness and initial VS Code integration.

Phase 4 — Environment Intelligence

Integrated hardware, runtime, model inventory, software version detection, discovery and compatibility information.

Phase 5 — Controlled Self-Improvement

Recommendation evaluation, improvement workflows, approvals and outcome validation.

Phase 6 — IntelliJ and Stabilization

JetBrains integration, broader regression testing, packaging and release preparation.

13. Architectural Success Criteria

EvolveAI should ultimately provide one coherent intelligence platform.

A user should be able to:

Understand their local AI environment.
Select and operate appropriate models.
Interact through desktop chat or their preferred IDE.
Inspect and control all relevant context.
Reuse the same capabilities across clients.
Understand why the system makes recommendations.
Approve and validate meaningful improvements.
Retain control over their information and development workflow.

The defining principle: EvolveAI should make its user more capable, not make the user less necessary.