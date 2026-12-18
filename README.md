# EvolveAI

**Your local AI. Continuously evolving.**

EvolveAI is a local-first AI assistant for VS Code, built on models running on your own machine through [Ollama](https://ollama.com). It has two ideas at its core:

1. **You control the context.** Decide what the model remembers, so long conversations stay sharp and fast.
2. **It helps you get better models.** Supervised self-improvement: EvolveAI knows your setup and goals, looks for better open-weight models, and, with your approval, installs and runs them.

## 1. Context you control (available now)

Long conversations get muddy and slow down. EvolveAI lets you steer what the model sees:

- **Priorities.** Mark any message or imported document as High, Medium, Low or Exclude. Every request honors them within the model's context window.
- **Start fresh from a summary.** Prioritize what matters, then start a new conversation seeded with an LLM-written summary of the important parts. The original conversation stays intact.
- **Documents.** Attach text and code files to a conversation and prioritize them like messages.
- **Nothing is lost.** Conversations are stored locally in SQLite. Trimming what the model sees never deletes your history.
- **Live context bar.** See how much of the model's window is in use.
- **Automatic context sizing.** The window is sized from your GPU memory and the model's limits, or set it yourself.

## 2. Supervised self-improvement (in development)

Local models improve quickly, and most people never find out what their hardware could run now. EvolveAI is meant to keep your local setup, its harness, getting better:

- **It knows your setup.** Hardware detection (CPU, memory, storage, GPU and VRAM) and your installed models.
- **It learns your goals.** Talk through what you use your local AI for, and it keeps those goals in mind.
- **It looks for better models.** It searches Hugging Face for open-weight models that fit your hardware and goals.
- **You approve every change.** Installing a model, switching to it, or changing a setting is proposed first and done only with your say-so, and should be reversible.
- **Seamless to run.** An approved model is pulled into Ollama, ready to select in chat.

**Where this stands.** The groundwork exists: hardware profiling, Ollama model inventory, and early crates for model discovery, hardware compatibility and recommendations, including a limited, naive Hugging Face search. These are not yet connected to the extension as a guided workflow. The chat view's Hardware tab is becoming the Self-Improvement tab, where this will live.

## Privacy

Conversations, documents and settings are stored on your machine and sent only to your local Ollama server. Model discovery (in development) contacts Hugging Face for public model information, and EvolveAI is designed to ask before downloading or installing anything.

## Requirements

- Windows x64
- [Ollama](https://ollama.com) installed and running, with at least one model pulled
- VS Code 1.85 or newer

## Settings

| Setting | Default | Description |
|---|---|---|
| `evolveai.ollama.endpoint` | `http://127.0.0.1:11434` | Address of your local Ollama server |
| `evolveai.defaultModel` | empty | Model to preselect in chat |
| `evolveai.contextTokens` | `0` | Context window in tokens. `0` chooses automatically (up to 32768). A number uses exactly that, capped at the model's maximum. |

## Building from source

Requires Rust, Node.js 20+ and VS Code.

```powershell
# build the backend, compile the extension, and package a .vsix
powershell -ExecutionPolicy Bypass -File scripts/package-extension.ps1

# install the result
code --install-extension apps/vscode-extension/evolveai-win32-x64-0.1.0.vsix --force
```

Run the tests with `cargo test --workspace`. For development, open the repo in VS Code and press F5; the debug host uses `target/debug` automatically.

## Repository layout

| Path | Purpose |
|---|---|
| `apps/backend` | Rust backend process (JSON-RPC over stdin/stdout) |
| `apps/vscode-extension` | VS Code extension and React webview |
| `crates/database` | SQLite persistence, conversations, context items |
| `crates/context_manager` | Priority-aware context selection |
| `crates/agent`, `crates/llm`, `providers/ollama` | Model access and tool-calling loop |
| `crates/model_manager`, `crates/hardware` | Model inventory, context sizing, hardware detection |
| `crates/discovery`, `crates/compatibility`, `crates/recommendations`, `crates/research` | Early model-discovery groundwork for self-improvement |
| `docs/CHECKPOINT.md` | Current development status |

## Roadmap

**Next: supervised self-improvement**
- Self-Improvement tab: your setup, your goals, and what EvolveAI would change
- Hardware-aware model recommendations, with your approval before any download
- One-step install and switch for an approved model
- Compare a candidate model with your current one on your own prompts
- Suggestions for tuning the harness: context size, prompts, tools

**Also planned**
- Workspace files as context sources
- Stop-generation control
- Additional model providers
- macOS and Linux builds

## License

MIT