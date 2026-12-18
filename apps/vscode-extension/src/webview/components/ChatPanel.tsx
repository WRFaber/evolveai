
import React, {
    useEffect,
    useMemo,
    useRef,
    useState
} from "react";

import "../styles/chat.css";
import MarkdownMessage from "./MarkdownMessage";
import type { ContextItem, ContextPriority, ContextStats } from "../types";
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

interface Conversation {
    id: number;
    title: string;
    created_at: number;
    updated_at: number;
}

interface Props {
    onSend: (
        model: string,
        messages: ChatMessage[],
        priorities: number[]
    ) => void;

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

    conversations: Conversation[];
    activeConversationId: number | null;
    conversationLoading: boolean;

    onSelectConversation: (id: number) => void;
    onRenameConversation: (id: number, title: string) => void;
    onDeleteConversation: (id: number) => void;
    onSearchConversations: (query: string) => void;

    conversationSearchResults: Conversation[];
    contextItems: ContextItem[];
    contextStats: ContextStats | null;
    onSetPriority: (itemId: number, priority: ContextPriority) => void;
    onSummarize: () => void;
    onImportDocuments: () => void;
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
    onNewChat,
    conversations,
    activeConversationId,
    conversationLoading,
    onSelectConversation,
    onRenameConversation,
    onDeleteConversation,
    onSearchConversations,
    conversationSearchResults,
    contextItems,
    contextStats,
    onSetPriority,
    onSummarize,
    onImportDocuments,
}: Props) {

    // ----------------------------------------
    // STATE
    // ----------------------------------------

    const [input, setInput] = useState("");

    const [sidebarOpen, setSidebarOpen] = useState(false);
    const [contextOpen, setContextOpen] = useState(false);

    const [search, setSearch] = useState("");
    const [searchOpen, setSearchOpen] = useState(false);

    const [historySearch, setHistorySearch] = useState("");

    const [priorities, setPriorities] = useState<
        Record<number, Priority>
    >({});

    const [contextNotice, setContextNotice] = useState("");

    // Rename dialog state.
    const [renamingConversationId, setRenamingConversationId] =
        useState<number | null>(null);

    const [renameTitle, setRenameTitle] = useState("");

    // Delete confirmation state.
    const [deletingConversationId, setDeletingConversationId] =
        useState<number | null>(null);

    // ----------------------------------------
    // REFS
    // ----------------------------------------

    const messagesContainerRef = useRef<HTMLElement | null>(null);

    const shouldAutoScrollRef = useRef(true);

    const bottomAnchorRef = useRef<HTMLDivElement | null>(null);

    // ----------------------------------------
    // SCROLL MANAGEMENT
    // ----------------------------------------

    const handleMessagesScroll = () => {
        const container = messagesContainerRef.current;

        if (!container) return;

        const distanceFromBottom =
            container.scrollHeight -
            container.scrollTop -
            container.clientHeight;

        shouldAutoScrollRef.current = distanceFromBottom < 96;
    };

    useEffect(() => {
        if (!shouldAutoScrollRef.current) return;

        const anchor = bottomAnchorRef.current;

        if (!anchor) return;

        anchor.scrollIntoView({
            behavior: "auto",
            block: "end"
        });
    }, [messages, loading]);

    // ----------------------------------------
    // CONVERSATION SEARCH
    // ----------------------------------------

    useEffect(() => {
        onSearchConversations(historySearch);
    }, [historySearch]);

    const displayedConversations = useMemo(() => {
        if (!historySearch.trim()) {
            return conversations;
        }

        return conversationSearchResults;
    }, [
        historySearch,
        conversations,
        conversationSearchResults
    ]);

    // ----------------------------------------
    // MESSAGE SEARCH
    // ----------------------------------------

    const filteredMessages = useMemo(() => {
        const query = search.trim().toLowerCase();

        return messages
            .map((message, index) => ({
                ...message,
                originalIndex: index
            }))
            .filter(message =>
                message.content.toLowerCase().includes(query)
            );
    }, [messages, search]);

    // ----------------------------------------
    // PRIORITY MANAGEMENT
    // ----------------------------------------

    const highPriorityCount = contextItems.filter(
        item => item.priority === "high"
    ).length;

    // ----------------------------------------
    // SEND MESSAGE
    // ----------------------------------------

    const sendMessage = () => {
        const content = input.trim();

        if (!content || !selectedModel || loading) {
            return;
        }

        const updatedMessages: ChatMessage[] = [
            ...messages,
            {
                role: "user",
                content
            }
        ];

        shouldAutoScrollRef.current = true;

        setInput("");

        const priorityIndexes = Object.entries(priorities)
            .filter(([, priority]) => priority === "high")
            .map(([index]) => Number(index));

        onSend(
            selectedModel,
            updatedMessages,
            priorityIndexes
        );
    };

    // ----------------------------------------
    // NEW CONVERSATION
    // ----------------------------------------

    const startNewChat = () => {
        if (loading) return;

        setInput("");
        setSearch("");
        setPriorities({});
        setContextNotice("");
        setContextOpen(false);

        setRenamingConversationId(null);
        setDeletingConversationId(null);

        onNewChat();
    };

    // ----------------------------------------
    // RENAME CONVERSATION
    // ----------------------------------------

    const startRename = (conversation: Conversation) => {
        setDeletingConversationId(null);

        setRenamingConversationId(conversation.id);
        setRenameTitle(conversation.title);
    };

    const cancelRename = () => {
        setRenamingConversationId(null);
        setRenameTitle("");
    };

    const confirmRename = () => {
        const title = renameTitle.trim();

        if (!title || renamingConversationId === null) {
            return;
        }

        onRenameConversation(
            renamingConversationId,
            title
        );

        setRenamingConversationId(null);
        setRenameTitle("");
    };

    // ----------------------------------------
    // DELETE CONVERSATION
    // ----------------------------------------

    const startDelete = (conversationId: number) => {
        setRenamingConversationId(null);
        setDeletingConversationId(conversationId);
    };

    const cancelDelete = () => {
        setDeletingConversationId(null);
    };

    const confirmDelete = () => {
        if (deletingConversationId === null) {
            return;
        }

        onDeleteConversation(deletingConversationId);

        setDeletingConversationId(null);
    };

    // ----------------------------------------
    // CONTEXT MANAGEMENT
    // ----------------------------------------

    const handleRecompress = () => {
        if (loading || activeConversationId === null || messages.length === 0) {
            return;
        }

        onSummarize();
    };

    return (
        <div className="chat-workspace">

            {/* HEADER */}

            <header className="workspace-header">
                <div className="header-left">
                    <button
                        className="icon-button"
                        onClick={() => setSidebarOpen(previous => !previous)}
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
                        onClick={() => setSearchOpen(previous => !previous)}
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

            {/* CURRENT CONVERSATION SEARCH */}

            {searchOpen && (
                <div className="search-bar">
                    <input
                        autoFocus
                        value={search}
                        onChange={event => setSearch(event.target.value)}
                        placeholder="Search current conversation..."
                    />

                    <button
                        onClick={() => {
                            setSearch("");
                            setSearchOpen(false);
                        }}
                    >
                        Close
                    </button>
                </div>
            )}

            {/* CONTEXT OVERVIEW */}

            <section className="context-card">
                <button
                    className="context-overview"
                    onClick={() => setContextOpen(previous => !previous)}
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
                        <div
                            className="context-progress-fill"
                            style={{
                                width: `${Math.min(contextStats?.utilization_percent ?? 0, 100)}%`
                            }}
                        />
                    </div>

                    <div className="context-bottom">
                        <span>
                            {contextStats
                                ? `${contextStats.estimated_tokens} / ${contextStats.available_tokens} tokens (${Math.round(contextStats.utilization_percent)}%)`
                                : "Context usage unavailable"}
                        </span>
                        <span>
                            {highPriorityCount} priority items
                            {contextStats && contextStats.removed_messages > 0
                                ? ` · ${contextStats.removed_messages} trimmed`
                                : ""}
                        </span>
                    </div>
                </button>

                {contextOpen && (
                    <div className="context-expanded">
                        <button
                            className="recompress-button"
                            disabled={loading || activeConversationId === null}
                            onClick={onImportDocuments}
                        >
                            Add document to context
                        </button>
                        <div className="context-section-heading">
                            <div>
                                <h3>Context Management</h3>
                                <p>
                                    Control what matters most to the model.
                                </p>
                            </div>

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
                            {contextItems.length === 0 && (
                                <p className="muted-text">
                                    Messages will appear here when you start chatting.
                                </p>
                            )}

                            {contextItems.map(item => (
                                <div className="priority-item" key={item.id}>
                                    <div className="priority-message">
                                        <span className="priority-role">
                                            {item.role === "user"
                                                ? "YOU"
                                                : item.role === "tool"
                                                    ? "TOOL"
                                                    : "EVOLVEAI"}
                                        </span>

                                        <span className="priority-content">
                                            {item.content}
                                        </span>
                                    </div>

                                    <select
                                        className="priority-button"
                                        value={item.priority}
                                        disabled={loading}
                                        onChange={event =>
                                            onSetPriority(
                                                item.id,
                                                event.target.value as ContextPriority
                                            )
                                        }
                                    >
                                        <option value="high">High</option>
                                        <option value="medium">Medium</option>
                                        <option value="low">Low</option>
                                        <option value="exclude">Exclude</option>
                                    </select>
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
                                ↻ Compress To New Chat
                            </button>
                        </div>
                    </div>
                )}
            </section>

            {/* WORKSPACE BODY */}

            <div className="workspace-body">

                {/* SIDEBAR */}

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
                            CONVERSATION HISTORY
                        </div>

                        <input
                            className="conversation-search"
                            type="search"
                            placeholder="Search conversations..."
                            value={historySearch}
                            onChange={event =>
                                setHistorySearch(event.target.value)
                            }
                        />

                        <div className="conversation-list">

                            {displayedConversations.length === 0 && (
                                <p className="muted-text">
                                    {historySearch.trim()
                                        ? "No matching conversations found."
                                        : "No saved conversations yet."}
                                </p>
                            )}

                            {displayedConversations.map(conversation => (
                                <div
                                    key={conversation.id}
                                    className={`sidebar-conversation ${activeConversationId === conversation.id
                                        ? "active"
                                        : ""
                                        }`}
                                >
                                    <div className="conversation-main-row">
                                        <button
                                            className="conversation-select"
                                            onClick={() =>
                                                onSelectConversation(conversation.id)
                                            }
                                            disabled={conversationLoading || loading}
                                            title={conversation.title}
                                        >
                                            <span className="conversation-indicator" />

                                            <span className="conversation-details">
                                                <strong>
                                                    {conversation.title}
                                                </strong>

                                                <small>
                                                    {new Date(
                                                        conversation.updated_at * 1000
                                                    ).toLocaleDateString()}
                                                </small>
                                            </span>
                                        </button>

                                        <div className="conversation-actions">

                                            <button
                                                title="Rename conversation"
                                                aria-label="Rename conversation"
                                                onClick={() =>
                                                    startRename(conversation)
                                                }
                                                disabled={loading || conversationLoading}
                                            >
                                                ✎
                                            </button>

                                            <button
                                                title="Delete conversation"
                                                aria-label="Delete conversation"
                                                onClick={() =>
                                                    startDelete(conversation.id)
                                                }
                                                disabled={loading || conversationLoading}
                                            >
                                                ×
                                            </button>

                                        </div>
                                    </div>
                                    {/* INLINE RENAME */}

                                    {renamingConversationId === conversation.id && (
                                        <div className="conversation-edit">
                                            <input
                                                autoFocus
                                                value={renameTitle}
                                                onChange={event =>
                                                    setRenameTitle(event.target.value)
                                                }
                                                onKeyDown={event => {
                                                    if (event.key === "Enter") {
                                                        confirmRename();
                                                    }

                                                    if (event.key === "Escape") {
                                                        cancelRename();
                                                    }
                                                }}
                                                placeholder="Conversation name"
                                            />

                                            <div className="conversation-edit-actions">
                                                <button
                                                    onClick={confirmRename}
                                                    disabled={!renameTitle.trim()}
                                                >
                                                    Save
                                                </button>

                                                <button onClick={cancelRename}>
                                                    Cancel
                                                </button>
                                            </div>
                                        </div>
                                    )}

                                    {/* INLINE DELETE CONFIRMATION */}

                                    {deletingConversationId === conversation.id && (
                                        <div className="conversation-delete-confirm">
                                            <p>
                                                Delete this conversation?
                                            </p>

                                            <div className="conversation-edit-actions">
                                                <button
                                                    onClick={confirmDelete}
                                                >
                                                    Delete
                                                </button>

                                                <button onClick={cancelDelete}>
                                                    Cancel
                                                </button>
                                            </div>
                                        </div>
                                    )}
                                </div>
                            ))}
                        </div>

                        <div className="sidebar-footer">
                            <span className="connection-indicator" />
                            Local Ollama connection
                        </div>
                    </aside>
                )}

                {/* MAIN CHAT */}

                <main className="chat-main">

                    {modelsError && (
                        <div className="chat-notice" role="alert">
                            {modelsError}
                        </div>
                    )}

                    {/* MODEL SELECTOR */}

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

                    {/* MESSAGES */}

                    <section
                        className="chat-messages"
                        ref={messagesContainerRef}
                        onScroll={handleMessagesScroll}
                    >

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
                                        {message.role === "assistant" ? (
                                            <MarkdownMessage
                                                content={message.content}
                                            />
                                        ) : (
                                            message.content
                                        )}
                                    </div>
                                </div>
                            </article>
                        ))}

                        {/* THINKING INDICATOR */}

                        {loading &&
                            messages[messages.length - 1]?.role !== "assistant" && (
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

                        <div
                            ref={bottomAnchorRef}
                            aria-hidden="true"
                        />
                    </section>

                    {/* CHAT ERROR */}

                    {error && (
                        <div className="chat-error" role="alert">
                            {error}
                        </div>
                    )}

                    {/* CHAT COMPOSER */}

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
