# EvolveAI

**Your local AI. Continuously evolving.**

A local-first AI assistant for VS Code, running on your own models through [Ollama](https://ollama.com).

## You control the context

- Mark any message or document as **High, Medium, Low or Exclude**, and the model sees only what you choose.
- **Start fresh from a summary** when a conversation gets muddy. The original stays intact.
- **Attach documents** and prioritize them like messages.
- A **live context bar** shows how much of the model's window you're using, sized automatically from your GPU.
- Everything is stored locally. Trimming context never deletes your history.

## Supervised self-improvement (coming)

EvolveAI is being built to look for better local models for your hardware and goals, and to install and run them for you, only with your approval. The groundwork is in place; the guided workflow is in development.

## Requirements

- Windows x64
- [Ollama](https://ollama.com) installed and running, with at least one model pulled

## Settings

- `evolveai.ollama.endpoint`: your local Ollama server (default `http://127.0.0.1:11434`)
- `evolveai.defaultModel`: model to preselect in chat
- `evolveai.contextTokens`: context window in tokens; `0` (default) chooses automatically

## Privacy

Conversations and documents stay on your machine and go only to your local Ollama server. Model discovery, once available, will contact Hugging Face for public model information and ask before installing anything.