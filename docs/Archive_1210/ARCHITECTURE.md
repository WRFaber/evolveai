# EvolveAI System Architecture

## Vision

EvolveAI is a modular, locally operated AI ecosystem designed to work
symbiotically with locally installed language models.

Rather than functioning as a standalone chatbot, EvolveAI provides
tools, information, orchestration, and controlled execution capabilities
to the active local LLM.

The LLM provides reasoning and interpretation.
EvolveAI provides capabilities and execution.

## Core Principles

1. Local-first operation.
2. Model independence.
3. Modular Rust architecture.
4. Tool-driven intelligence.
5. Human-controlled modifications.
6. Transparent decision-making.
7. Persistent system knowledge.
8. Incremental self-improvement.

## High-Level Architecture

User Interface
    |
    v
Application Controller
    |
    v
Agent Orchestrator
    |
    +---- LLM Provider
    |       |
    |       +---- Ollama
    |       +---- Future providers
    |
    +---- Tool Registry
    |       |
    |       +---- Hardware Discovery
    |       +---- Model Discovery
    |       +---- Model Inventory
    |       +---- Web Research
    |       +---- System Diagnostics
    |       +---- Improvement Planning
    |
    +---- Memory and Knowledge
    |
    +---- Improvement Planner
    |
    +---- Approval and Execution
            |
            +---- Model Downloads
            +---- Configuration Changes
            +---- Repository Updates

## Major Components

### LLM Provider

Communicates with the currently configured local language model.

The provider should support:
- Model identification.
- Chat completion.
- Conversation history.
- Tool definitions.
- Tool-call responses.
- Streaming responses where supported.

Ollama is the initial implementation.

### Agent Orchestrator

Coordinates the interaction between the LLM and available tools.

Responsibilities:
- Construct prompts.
- Supply tool definitions.
- Process model responses.
- Validate requested tool calls.
- Execute approved tools.
- Return results to the LLM.
- Maintain conversation state.
- Enforce execution limits.

### Tool Registry

Provides a consistent interface for registering Rust capabilities.

Tools should expose:
- Unique identifier.
- Description.
- Input schema.
- Execution handler.
- Permission requirements.
- Result format.

### Memory System

Maintains persistent information about:
- Hardware.
- Installed models.
- Model capabilities.
- Previous recommendations.
- Research results.
- Approved changes.
- System configuration.
- Improvement history.

### Improvement Planner

Converts LLM analysis into structured proposals.

A proposal should contain:
- Identified opportunity.
- Supporting evidence.
- Expected benefit.
- Resource requirements.
- Risks.
- Proposed changes.
- Validation strategy.
- Rollback strategy.

### Execution Manager

Responsible for carrying out approved changes.

The LLM must not directly modify the filesystem or execute arbitrary
commands without passing through controlled execution interfaces.

## Design Philosophy

EvolveAI should not depend on one particular model.

The active model should be replaceable without rewriting the application.

Different models may eventually perform different roles:
- General reasoning.
- Coding assistance.
- Research analysis.
- Model evaluation.
- Routine classification.

The system should remain useful even when the LLM is unavailable.
