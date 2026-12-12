
import React, { useMemo, useState } from "react";
import "../styles/chat.css";

interface ChatMessage {
    role: "user" | "assistant";
    content: string;
}

interface LocalModel {
    name: string;
    model_id: string;
    size_bytes: number;
    parameter_size?: string;
    quantization_level?: string;
}

interface Props {
    onSend: (model: string, messages: ChatMessage[]) => void;
    messages: ChatMessage[];
    loading: boolean;
    error: string | null;
    models: LocalModel[];
    selectedModel: string;
    onModelChange: (model: string) => void;
    onRefreshModels: () => void;
    modelsLoading: boolean;
    modelsError: string | null;
    onNewChat: () => void;
}

type Priority = "high" | "normal" | "low";

export default function ChatPanel({
    onSend,
    messages,
    loading,
    error,
    models,
    selectedModel,
    onModelChange,
    onRefreshModels,
    modelsLoading,
    modelsError,
    onNewChat
}: Props) {
    const [input, setInput] = useState("");
    const [sidebarOpen, setSidebarOpen] = useState(false);
    const [contextOpen, setContextOpen] = useState(false);
    const [search, setSearch] = useState("");
    const [searchOpen, setSearchOpen] = useState(false);
    const [priorities, setPriorities] = useState<
        Record<number, Priority>
    >({});
    const [contextNotice, setContextNotice] = useState("");

    const filteredMessages = useMemo(() => {
        return messages
            .map((message, index) => ({
                ...message,
                originalIndex: index
            }))
            .filter(message =>
                message.content.toLowerCase().includes(
                    search.trim().toLowerCase()
                )
            );
    }, [messages, search]);

    const highPriorityCount = Object.values(priorities)
        .filter(priority => priority === "high").length;

    const sendMessage = () => {
        const content = input.trim();

        if (!content || !selectedModel || loading) return;

        const updatedMessages: ChatMessage[] = [
            ...messages,
            { role: "user", content }
        ];

        setInput("");
        onSend(selectedModel, updatedMessages);
    };

    const startNewChat = () => {
        if (loading) return;

        setInput("");
        setSearch("");
        setPriorities({});
        setContextNotice("");
        setContextOpen(false);
        onNewChat();
    };

    const togglePriority = (index: number) => {
        setPriorities(previous => ({
            ...previous,
            [index]: previous[index] === "high"
                ? "normal"
                : "high"
        }));
    };

    const handleRecompress = () => {
        setContextNotice(
            "Context Engine integration is pending. Priority selections are retained locally."
        );
    };

    return (
        <div className="chat-workspace">

            <header className="workspace-header">
                <div className="header-left">
                    <button
                        className="icon-button"
                        onClick={() => setSidebarOpen(!sidebarOpen)}
                        title="Toggle sidebar"
                        aria-label="Toggle conversation sidebar"
                    >
                        ☰
                    </button>

                    <div className="brand-icon">E</div>

                    <div className="brand-text">
                        <h1>EvolveAI</h1>
                        <span>
                            Local intelligence. Your environment.
                        </span>
                    </div>
                </div>

                <div className="header-actions">
                    <button
                        className="icon-button"
                        onClick={() => setSearchOpen(!searchOpen)}
                        disabled={messages.length === 0}
                    >
                        Search
                    </button>

                    <button
                        className="new-chat-button"
                        onClick={startNewChat}
                        disabled={loading}
                    >
                        + New chat
                    </button>
                </div>
            </header>

            {searchOpen && (
                <div className="search-bar">
                    <input
                        autoFocus
                        value={search}
                        onChange={event =>
                            setSearch(event.target.value)
                        }
                        placeholder="Search current conversation..."
                    />

                    <button onClick={() => {
                        setSearch("");
                        setSearchOpen(false);
                    }}>
                        Close
                    </button>
                </div>
            )}

            {/* Persistent context overview */}

            <section className="context-card">
                <button
                    className="context-overview"
                    onClick={() => setContextOpen(!contextOpen)}
                    aria-expanded={contextOpen}
                >
                    <div className="context-top">
                        <div className="context-title">
                            <span className="context-icon">◈</span>
                            <div>
                                <strong>Context Window</strong>
                                <small>Context Engine</small>
                            </div>
                        </div>

                        <div className="context-summary">
                            <strong>Not connected</strong>
                            <span>
                                {messages.length} messages · Usage pending
                            </span>
                        </div>

                        <span className="context-chevron">
                            {contextOpen ? "⌃" : "⌄"}
                        </span>
                    </div>

                    <div className="context-progress">
                        <div className="context-progress-fill" />
                    </div>

                    <div className="context-bottom">
                        <span>Context usage unavailable</span>
                        <span>
                            {highPriorityCount} priority items
                        </span>
                    </div>
                </button>

                {contextOpen && (
                    <div className="context-expanded">

                        <div className="context-section-heading">
                            <div>
                                <h3>Context Management</h3>
                                <p>
                                    Control what matters most to the model.
                                </p>
                            </div>

                            <span className="pending-label">
                                NOT CONNECTED
                            </span>
                        </div>

                        <div className="context-stats">
                            <div className="context-stat">
                                <span>Messages</span>
                                <strong>{messages.length}</strong>
                            </div>

                            <div className="context-stat">
                                <span>Prioritized</span>
                                <strong>{highPriorityCount}</strong>
                            </div>

                            <div className="context-stat">
                                <span>Files</span>
                                <strong>0</strong>
                            </div>
                        </div>

                        <div className="context-divider" />

                        <div className="context-section-heading">
                            <div>
                                <h3>Conversation priorities</h3>
                                <p>
                                    Mark important messages to preserve.
                                </p>
                            </div>
                        </div>

                        <div className="priority-list">
                            {messages.length === 0 && (
                                <p className="muted-text">
                                    Messages will appear here when you start chatting.
                                </p>
                            )}

                            {messages.map((message, index) => (
                                <div
                                    className="priority-item"
                                    key={index}
                                >
                                    <div className="priority-message">
                                        <span className="priority-role">
                                            {message.role === "user"
                                                ? "YOU"
                                                : "EVOLVEAI"}
                                        </span>

                                        <span className="priority-content">
                                            {message.content}
                                        </span>
                                    </div>

                                    <button
                                        className={`priority-button ${priorities[index] === "high"
                                                ? "priority-active"
                                                : ""
                                            }`}
                                        onClick={() =>
                                            togglePriority(index)
                                        }
                                    >
                                        {priorities[index] === "high"
                                            ? "★ Important"
                                            : "☆ Prioritize"}
                                    </button>
                                </div>
                            ))}
                        </div>

                        <div className="context-divider" />

                        <div className="context-section-heading">
                            <div>
                                <h3>Context files</h3>
                                <p>
                                    Files selected for future context injection.
                                </p>
                            </div>
                        </div>

                        <div className="context-files-empty">
                            <span>◇</span>
                            <p>No files attached to context.</p>
                            <small>
                                Workspace file integration is pending.
                            </small>
                        </div>

                        {contextNotice && (
                            <div className="context-notice">
                                {contextNotice}
                            </div>
                        )}

                        <div className="context-actions">
                            <button
                                className="recompress-button"
                                onClick={handleRecompress}
                            >
                                ↻ Recompress Context
                            </button>
                        </div>
                    </div>
                )}
            </section>

            {/* Main workspace and sidebar */}

            <div className="workspace-body">

                {sidebarOpen && (
                    <aside className="conversation-sidebar">
                        <div className="sidebar-heading">
                            <span>WORKSPACE</span>
                            <button
                                className="sidebar-close"
                                onClick={() => setSidebarOpen(false)}
                            >
                                ×
                            </button>
                        </div>

                        <button
                            className="sidebar-new-chat"
                            onClick={startNewChat}
                            disabled={loading}
                        >
                            + New conversation
                        </button>

                        <div className="sidebar-section-label">
                            CURRENT CONVERSATION
                        </div>

                        <div className="sidebar-conversation active">
                            <span className="conversation-indicator" />
                            <div>
                                <strong>Current chat</strong>
                                <small>
                                    {messages.length} messages
                                </small>
                            </div>
                        </div>

                        <div className="sidebar-footer">
                            <span className="connection-indicator" />
                            Local Ollama connection
                        </div>
                    </aside>
                )}

                <main className="chat-main">

                    {modelsError && (
                        <div className="chat-notice" role="alert">
                            {modelsError}
                        </div>
                    )}

                    <div className="model-toolbar">
                        <div className="model-selector">
                            <label htmlFor="model-select">
                                ACTIVE MODEL
                            </label>

                            <select
                                id="model-select"
                                value={selectedModel}
                                onChange={event =>
                                    onModelChange(event.target.value)
                                }
                                disabled={loading || modelsLoading}
                            >
                                {models.length === 0 && (
                                    <option value="">
                                        No models available
                                    </option>
                                )}

                                {models.map(model => (
                                    <option
                                        key={model.model_id}
                                        value={model.name}
                                    >
                                        {model.name}
                                        {model.parameter_size
                                            ? ` · ${model.parameter_size}`
                                            : ""}
                                    </option>
                                ))}
                            </select>
                        </div>

                        <button
                            className="model-refresh"
                            onClick={onRefreshModels}
                            disabled={modelsLoading || loading}
                            title="Refresh installed models"
                        >
                            {modelsLoading ? "Loading..." : "↻"}
                        </button>
                    </div>

                    <section className="chat-messages">

                        {messages.length === 0 && (
                            <div className="chat-empty">
                                <div className="chat-empty-icon">E</div>

                                <h2>Welcome to EvolveAI</h2>

                                <p>
                                    Your local AI development assistant.
                                    Start a conversation to get going.
                                </p>

                                <div className="chat-empty-hint">
                                    <span>LOCAL</span>
                                    <span>PRIVATE</span>
                                    <span>MODEL POWERED</span>
                                </div>
                            </div>
                        )}

                        {filteredMessages.length === 0 &&
                            messages.length > 0 && (
                                <div className="chat-empty">
                                    <p>No matching messages found.</p>
                                </div>
                            )}

                        {filteredMessages.map(message => (
                            <article
                                key={message.originalIndex}
                                className={`chat-message ${message.role}`}
                            >
                                <div className="message-avatar">
                                    {message.role === "user" ? "Y" : "E"}
                                </div>

                                <div className="message-body">
                                    <div className="message-meta">
                                        <span>
                                            {message.role === "user"
                                                ? "You"
                                                : "EvolveAI"}
                                        </span>

                                        <span className="message-role-label">
                                            {message.role === "user"
                                                ? "USER"
                                                : "ASSISTANT"}
                                        </span>
                                    </div>

                                    <div className="message-bubble">
                                        {message.content}
                                    </div>
                                </div>
                            </article>
                        ))}

                        {loading && (
                            <article className="chat-message assistant">
                                <div className="message-avatar">E</div>

                                <div className="message-body">
                                    <div className="message-meta">
                                        <span>EvolveAI</span>
                                    </div>

                                    <div className="message-bubble thinking">
                                        <span className="thinking-dot" />
                                        <span className="thinking-dot" />
                                        <span className="thinking-dot" />
                                    </div>
                                </div>
                            </article>
                        )}
                    </section>

                    {error && (
                        <div className="chat-error" role="alert">
                            {error}
                        </div>
                    )}

                    <footer className="chat-composer">
                        <div className="composer-box">
                            <textarea
                                value={input}
                                onChange={event =>
                                    setInput(event.target.value)
                                }
                                onKeyDown={event => {
                                    if (
                                        event.key === "Enter" &&
                                        !event.shiftKey
                                    ) {
                                        event.preventDefault();
                                        sendMessage();
                                    }
                                }}
                                placeholder="Message EvolveAI..."
                                disabled={loading || !selectedModel}
                                rows={3}
                            />

                            <div className="composer-footer">
                                <span className="composer-hint">
                                    Shift + Enter for new line
                                </span>

                                <button
                                    className="send-button"
                                    onClick={sendMessage}
                                    disabled={
                                        loading ||
                                        !input.trim() ||
                                        !selectedModel
                                    }
                                >
                                    {loading ? "Thinking..." : "Send ↑"}
                                </button>
                            </div>
                        </div>

                        <p className="chat-footer-note">
                            Running locally through Ollama
                        </p>
                    </footer>
                </main>
            </div>
        </div>
    );
}

