"use strict";
var __importDefault = (this && this.__importDefault) || function (mod) {
    return (mod && mod.__esModule) ? mod : { "default": mod };
};
Object.defineProperty(exports, "__esModule", { value: true });
exports.default = ChatPanel;
const jsx_runtime_1 = require("react/jsx-runtime");
const react_1 = require("react");
require("../styles/chat.css");
const MarkdownMessage_1 = __importDefault(require("./MarkdownMessage"));
function ChatPanel({ onSend, messages, loading, error, models, selectedModel, onModelChange, onRefreshModels, modelsLoading, modelsError, onNewChat, conversations, activeConversationId, conversationLoading, onSelectConversation, onRenameConversation, onDeleteConversation, onSearchConversations, conversationSearchResults }) {
    // ----------------------------------------
    // STATE
    // ----------------------------------------
    const [input, setInput] = (0, react_1.useState)("");
    const [sidebarOpen, setSidebarOpen] = (0, react_1.useState)(false);
    const [contextOpen, setContextOpen] = (0, react_1.useState)(false);
    const [search, setSearch] = (0, react_1.useState)("");
    const [searchOpen, setSearchOpen] = (0, react_1.useState)(false);
    const [historySearch, setHistorySearch] = (0, react_1.useState)("");
    const [priorities, setPriorities] = (0, react_1.useState)({});
    const [contextNotice, setContextNotice] = (0, react_1.useState)("");
    // Rename dialog state.
    const [renamingConversationId, setRenamingConversationId] = (0, react_1.useState)(null);
    const [renameTitle, setRenameTitle] = (0, react_1.useState)("");
    // Delete confirmation state.
    const [deletingConversationId, setDeletingConversationId] = (0, react_1.useState)(null);
    // ----------------------------------------
    // REFS
    // ----------------------------------------
    const messagesContainerRef = (0, react_1.useRef)(null);
    const shouldAutoScrollRef = (0, react_1.useRef)(true);
    const bottomAnchorRef = (0, react_1.useRef)(null);
    // ----------------------------------------
    // SCROLL MANAGEMENT
    // ----------------------------------------
    const handleMessagesScroll = () => {
        const container = messagesContainerRef.current;
        if (!container)
            return;
        const distanceFromBottom = container.scrollHeight -
            container.scrollTop -
            container.clientHeight;
        shouldAutoScrollRef.current = distanceFromBottom < 96;
    };
    (0, react_1.useEffect)(() => {
        if (!shouldAutoScrollRef.current)
            return;
        const anchor = bottomAnchorRef.current;
        if (!anchor)
            return;
        anchor.scrollIntoView({
            behavior: "auto",
            block: "end"
        });
    }, [messages, loading]);
    // ----------------------------------------
    // CONVERSATION SEARCH
    // ----------------------------------------
    (0, react_1.useEffect)(() => {
        onSearchConversations(historySearch);
    }, [historySearch]);
    const displayedConversations = (0, react_1.useMemo)(() => {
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
    const filteredMessages = (0, react_1.useMemo)(() => {
        const query = search.trim().toLowerCase();
        return messages
            .map((message, index) => ({
            ...message,
            originalIndex: index
        }))
            .filter(message => message.content.toLowerCase().includes(query));
    }, [messages, search]);
    // ----------------------------------------
    // PRIORITY MANAGEMENT
    // ----------------------------------------
    const highPriorityCount = Object.values(priorities)
        .filter(priority => priority === "high")
        .length;
    const togglePriority = (index) => {
        setPriorities(previous => ({
            ...previous,
            [index]: previous[index] === "high"
                ? "normal"
                : "high"
        }));
    };
    // ----------------------------------------
    // SEND MESSAGE
    // ----------------------------------------
    const sendMessage = () => {
        const content = input.trim();
        if (!content || !selectedModel || loading) {
            return;
        }
        const updatedMessages = [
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
        onSend(selectedModel, updatedMessages, priorityIndexes);
    };
    // ----------------------------------------
    // NEW CONVERSATION
    // ----------------------------------------
    const startNewChat = () => {
        if (loading)
            return;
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
    const startRename = (conversation) => {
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
        onRenameConversation(renamingConversationId, title);
        setRenamingConversationId(null);
        setRenameTitle("");
    };
    // ----------------------------------------
    // DELETE CONVERSATION
    // ----------------------------------------
    const startDelete = (conversationId) => {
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
        setContextNotice("Context Engine integration is pending. Priority selections are retained locally.");
    };
    // TEMPORARY STREAMING DIAGNOSTIC
    const lastMessage = messages[messages.length - 1];
    console.log("RENDER:", Date.now(), "Characters:", lastMessage?.content?.length, "Content:", lastMessage?.content);
    return ((0, jsx_runtime_1.jsxs)("div", { className: "chat-workspace", children: [(0, jsx_runtime_1.jsxs)("header", { className: "workspace-header", children: [(0, jsx_runtime_1.jsxs)("div", { className: "header-left", children: [(0, jsx_runtime_1.jsx)("button", { className: "icon-button", onClick: () => setSidebarOpen(previous => !previous), title: "Toggle sidebar", "aria-label": "Toggle conversation sidebar", children: "\u2630" }), (0, jsx_runtime_1.jsx)("div", { className: "brand-icon", children: "E" }), (0, jsx_runtime_1.jsxs)("div", { className: "brand-text", children: [(0, jsx_runtime_1.jsx)("h1", { children: "EvolveAI" }), (0, jsx_runtime_1.jsx)("span", { children: "Local intelligence. Your environment." })] })] }), (0, jsx_runtime_1.jsxs)("div", { className: "header-actions", children: [(0, jsx_runtime_1.jsx)("button", { className: "icon-button", onClick: () => setSearchOpen(previous => !previous), disabled: messages.length === 0, children: "Search" }), (0, jsx_runtime_1.jsx)("button", { className: "new-chat-button", onClick: startNewChat, disabled: loading, children: "+ New chat" })] })] }), searchOpen && ((0, jsx_runtime_1.jsxs)("div", { className: "search-bar", children: [(0, jsx_runtime_1.jsx)("input", { autoFocus: true, value: search, onChange: event => setSearch(event.target.value), placeholder: "Search current conversation..." }), (0, jsx_runtime_1.jsx)("button", { onClick: () => {
                            setSearch("");
                            setSearchOpen(false);
                        }, children: "Close" })] })), (0, jsx_runtime_1.jsxs)("section", { className: "context-card", children: [(0, jsx_runtime_1.jsxs)("button", { className: "context-overview", onClick: () => setContextOpen(previous => !previous), "aria-expanded": contextOpen, children: [(0, jsx_runtime_1.jsxs)("div", { className: "context-top", children: [(0, jsx_runtime_1.jsxs)("div", { className: "context-title", children: [(0, jsx_runtime_1.jsx)("span", { className: "context-icon", children: "\u25C8" }), (0, jsx_runtime_1.jsxs)("div", { children: [(0, jsx_runtime_1.jsx)("strong", { children: "Context Window" }), (0, jsx_runtime_1.jsx)("small", { children: "Context Engine" })] })] }), (0, jsx_runtime_1.jsxs)("div", { className: "context-summary", children: [(0, jsx_runtime_1.jsx)("strong", { children: "Not connected" }), (0, jsx_runtime_1.jsxs)("span", { children: [messages.length, " messages \u00B7 Usage pending"] })] }), (0, jsx_runtime_1.jsx)("span", { className: "context-chevron", children: contextOpen ? "⌃" : "⌄" })] }), (0, jsx_runtime_1.jsx)("div", { className: "context-progress", children: (0, jsx_runtime_1.jsx)("div", { className: "context-progress-fill" }) }), (0, jsx_runtime_1.jsxs)("div", { className: "context-bottom", children: [(0, jsx_runtime_1.jsx)("span", { children: "Context usage unavailable" }), (0, jsx_runtime_1.jsxs)("span", { children: [highPriorityCount, " priority items"] })] })] }), contextOpen && ((0, jsx_runtime_1.jsxs)("div", { className: "context-expanded", children: [(0, jsx_runtime_1.jsxs)("div", { className: "context-section-heading", children: [(0, jsx_runtime_1.jsxs)("div", { children: [(0, jsx_runtime_1.jsx)("h3", { children: "Context Management" }), (0, jsx_runtime_1.jsx)("p", { children: "Control what matters most to the model." })] }), (0, jsx_runtime_1.jsx)("span", { className: "pending-label", children: "NOT CONNECTED" })] }), (0, jsx_runtime_1.jsxs)("div", { className: "context-stats", children: [(0, jsx_runtime_1.jsxs)("div", { className: "context-stat", children: [(0, jsx_runtime_1.jsx)("span", { children: "Messages" }), (0, jsx_runtime_1.jsx)("strong", { children: messages.length })] }), (0, jsx_runtime_1.jsxs)("div", { className: "context-stat", children: [(0, jsx_runtime_1.jsx)("span", { children: "Prioritized" }), (0, jsx_runtime_1.jsx)("strong", { children: highPriorityCount })] }), (0, jsx_runtime_1.jsxs)("div", { className: "context-stat", children: [(0, jsx_runtime_1.jsx)("span", { children: "Files" }), (0, jsx_runtime_1.jsx)("strong", { children: "0" })] })] }), (0, jsx_runtime_1.jsx)("div", { className: "context-divider" }), (0, jsx_runtime_1.jsx)("div", { className: "context-section-heading", children: (0, jsx_runtime_1.jsxs)("div", { children: [(0, jsx_runtime_1.jsx)("h3", { children: "Conversation priorities" }), (0, jsx_runtime_1.jsx)("p", { children: "Mark important messages to preserve." })] }) }), (0, jsx_runtime_1.jsxs)("div", { className: "priority-list", children: [messages.length === 0 && ((0, jsx_runtime_1.jsx)("p", { className: "muted-text", children: "Messages will appear here when you start chatting." })), messages.map((message, index) => ((0, jsx_runtime_1.jsxs)("div", { className: "priority-item", children: [(0, jsx_runtime_1.jsxs)("div", { className: "priority-message", children: [(0, jsx_runtime_1.jsx)("span", { className: "priority-role", children: message.role === "user"
                                                            ? "YOU"
                                                            : "EVOLVEAI" }), (0, jsx_runtime_1.jsx)("span", { className: "priority-content", children: message.content })] }), (0, jsx_runtime_1.jsx)("button", { className: `priority-button ${priorities[index] === "high"
                                                    ? "priority-active"
                                                    : ""}`, onClick: () => togglePriority(index), children: priorities[index] === "high"
                                                    ? "★ Important"
                                                    : "☆ Prioritize" })] }, index)))] }), (0, jsx_runtime_1.jsx)("div", { className: "context-divider" }), (0, jsx_runtime_1.jsx)("div", { className: "context-section-heading", children: (0, jsx_runtime_1.jsxs)("div", { children: [(0, jsx_runtime_1.jsx)("h3", { children: "Context files" }), (0, jsx_runtime_1.jsx)("p", { children: "Files selected for future context injection." })] }) }), (0, jsx_runtime_1.jsxs)("div", { className: "context-files-empty", children: [(0, jsx_runtime_1.jsx)("span", { children: "\u25C7" }), (0, jsx_runtime_1.jsx)("p", { children: "No files attached to context." }), (0, jsx_runtime_1.jsx)("small", { children: "Workspace file integration is pending." })] }), contextNotice && ((0, jsx_runtime_1.jsx)("div", { className: "context-notice", children: contextNotice })), (0, jsx_runtime_1.jsx)("div", { className: "context-actions", children: (0, jsx_runtime_1.jsx)("button", { className: "recompress-button", onClick: handleRecompress, children: "\u21BB Recompress Context" }) })] }))] }), (0, jsx_runtime_1.jsxs)("div", { className: "workspace-body", children: [sidebarOpen && ((0, jsx_runtime_1.jsxs)("aside", { className: "conversation-sidebar", children: [(0, jsx_runtime_1.jsxs)("div", { className: "sidebar-heading", children: [(0, jsx_runtime_1.jsx)("span", { children: "WORKSPACE" }), (0, jsx_runtime_1.jsx)("button", { className: "sidebar-close", onClick: () => setSidebarOpen(false), children: "\u00D7" })] }), (0, jsx_runtime_1.jsx)("button", { className: "sidebar-new-chat", onClick: startNewChat, disabled: loading, children: "+ New conversation" }), (0, jsx_runtime_1.jsx)("div", { className: "sidebar-section-label", children: "CONVERSATION HISTORY" }), (0, jsx_runtime_1.jsx)("input", { className: "conversation-search", type: "search", placeholder: "Search conversations...", value: historySearch, onChange: event => setHistorySearch(event.target.value) }), (0, jsx_runtime_1.jsxs)("div", { className: "conversation-list", children: [displayedConversations.length === 0 && ((0, jsx_runtime_1.jsx)("p", { className: "muted-text", children: historySearch.trim()
                                            ? "No matching conversations found."
                                            : "No saved conversations yet." })), displayedConversations.map(conversation => ((0, jsx_runtime_1.jsxs)("div", { className: `sidebar-conversation ${activeConversationId === conversation.id
                                            ? "active"
                                            : ""}`, children: [(0, jsx_runtime_1.jsxs)("button", { className: "conversation-select", onClick: () => onSelectConversation(conversation.id), disabled: conversationLoading || loading, title: conversation.title, children: [(0, jsx_runtime_1.jsx)("span", { className: "conversation-indicator" }), (0, jsx_runtime_1.jsxs)("span", { className: "conversation-details", children: [(0, jsx_runtime_1.jsx)("strong", { children: conversation.title }), (0, jsx_runtime_1.jsx)("small", { children: new Date(conversation.updated_at * 1000).toLocaleDateString() })] })] }), (0, jsx_runtime_1.jsxs)("div", { className: "conversation-actions", children: [(0, jsx_runtime_1.jsx)("button", { title: "Rename conversation", "aria-label": "Rename conversation", onClick: () => startRename(conversation), disabled: loading || conversationLoading, children: "\u270E" }), (0, jsx_runtime_1.jsx)("button", { title: "Delete conversation", "aria-label": "Delete conversation", onClick: () => startDelete(conversation.id), disabled: loading || conversationLoading, children: "\u00D7" })] }), renamingConversationId === conversation.id && ((0, jsx_runtime_1.jsxs)("div", { className: "conversation-edit", children: [(0, jsx_runtime_1.jsx)("input", { autoFocus: true, value: renameTitle, onChange: event => setRenameTitle(event.target.value), onKeyDown: event => {
                                                            if (event.key === "Enter") {
                                                                confirmRename();
                                                            }
                                                            if (event.key === "Escape") {
                                                                cancelRename();
                                                            }
                                                        }, placeholder: "Conversation name" }), (0, jsx_runtime_1.jsxs)("div", { className: "conversation-edit-actions", children: [(0, jsx_runtime_1.jsx)("button", { onClick: confirmRename, disabled: !renameTitle.trim(), children: "Save" }), (0, jsx_runtime_1.jsx)("button", { onClick: cancelRename, children: "Cancel" })] })] })), deletingConversationId === conversation.id && ((0, jsx_runtime_1.jsxs)("div", { className: "conversation-delete-confirm", children: [(0, jsx_runtime_1.jsx)("p", { children: "Delete this conversation?" }), (0, jsx_runtime_1.jsxs)("div", { className: "conversation-edit-actions", children: [(0, jsx_runtime_1.jsx)("button", { onClick: confirmDelete, children: "Delete" }), (0, jsx_runtime_1.jsx)("button", { onClick: cancelDelete, children: "Cancel" })] })] }))] }, conversation.id)))] }), (0, jsx_runtime_1.jsxs)("div", { className: "sidebar-footer", children: [(0, jsx_runtime_1.jsx)("span", { className: "connection-indicator" }), "Local Ollama connection"] })] })), (0, jsx_runtime_1.jsxs)("main", { className: "chat-main", children: [modelsError && ((0, jsx_runtime_1.jsx)("div", { className: "chat-notice", role: "alert", children: modelsError })), (0, jsx_runtime_1.jsxs)("div", { className: "model-toolbar", children: [(0, jsx_runtime_1.jsxs)("div", { className: "model-selector", children: [(0, jsx_runtime_1.jsx)("label", { htmlFor: "model-select", children: "ACTIVE MODEL" }), (0, jsx_runtime_1.jsxs)("select", { id: "model-select", value: selectedModel, onChange: event => onModelChange(event.target.value), disabled: loading || modelsLoading, children: [models.length === 0 && ((0, jsx_runtime_1.jsx)("option", { value: "", children: "No models available" })), models.map(model => ((0, jsx_runtime_1.jsxs)("option", { value: model.name, children: [model.name, model.parameter_size
                                                                ? ` · ${model.parameter_size}`
                                                                : ""] }, model.model_id)))] })] }), (0, jsx_runtime_1.jsx)("button", { className: "model-refresh", onClick: onRefreshModels, disabled: modelsLoading || loading, title: "Refresh installed models", children: modelsLoading ? "Loading..." : "↻" })] }), (0, jsx_runtime_1.jsxs)("section", { className: "chat-messages", ref: messagesContainerRef, onScroll: handleMessagesScroll, children: [messages.length === 0 && ((0, jsx_runtime_1.jsxs)("div", { className: "chat-empty", children: [(0, jsx_runtime_1.jsx)("div", { className: "chat-empty-icon", children: "E" }), (0, jsx_runtime_1.jsx)("h2", { children: "Welcome to EvolveAI" }), (0, jsx_runtime_1.jsx)("p", { children: "Your local AI development assistant. Start a conversation to get going." }), (0, jsx_runtime_1.jsxs)("div", { className: "chat-empty-hint", children: [(0, jsx_runtime_1.jsx)("span", { children: "LOCAL" }), (0, jsx_runtime_1.jsx)("span", { children: "PRIVATE" }), (0, jsx_runtime_1.jsx)("span", { children: "MODEL POWERED" })] })] })), filteredMessages.length === 0 &&
                                        messages.length > 0 && ((0, jsx_runtime_1.jsx)("div", { className: "chat-empty", children: (0, jsx_runtime_1.jsx)("p", { children: "No matching messages found." }) })), filteredMessages.map(message => ((0, jsx_runtime_1.jsxs)("article", { className: `chat-message ${message.role}`, children: [(0, jsx_runtime_1.jsx)("div", { className: "message-avatar", children: message.role === "user" ? "Y" : "E" }), (0, jsx_runtime_1.jsxs)("div", { className: "message-body", children: [(0, jsx_runtime_1.jsxs)("div", { className: "message-meta", children: [(0, jsx_runtime_1.jsx)("span", { children: message.role === "user"
                                                                    ? "You"
                                                                    : "EvolveAI" }), (0, jsx_runtime_1.jsx)("span", { className: "message-role-label", children: message.role === "user"
                                                                    ? "USER"
                                                                    : "ASSISTANT" })] }), (0, jsx_runtime_1.jsx)("div", { className: "message-bubble", children: message.role === "assistant" ? ((0, jsx_runtime_1.jsx)(MarkdownMessage_1.default, { content: message.content })) : (message.content) })] })] }, message.originalIndex))), loading &&
                                        messages[messages.length - 1]?.role !== "assistant" && ((0, jsx_runtime_1.jsxs)("article", { className: "chat-message assistant", children: [(0, jsx_runtime_1.jsx)("div", { className: "message-avatar", children: "E" }), (0, jsx_runtime_1.jsxs)("div", { className: "message-body", children: [(0, jsx_runtime_1.jsx)("div", { className: "message-meta", children: (0, jsx_runtime_1.jsx)("span", { children: "EvolveAI" }) }), (0, jsx_runtime_1.jsxs)("div", { className: "message-bubble thinking", children: [(0, jsx_runtime_1.jsx)("span", { className: "thinking-dot" }), (0, jsx_runtime_1.jsx)("span", { className: "thinking-dot" }), (0, jsx_runtime_1.jsx)("span", { className: "thinking-dot" })] })] })] })), (0, jsx_runtime_1.jsx)("div", { ref: bottomAnchorRef, "aria-hidden": "true" })] }), error && ((0, jsx_runtime_1.jsx)("div", { className: "chat-error", role: "alert", children: error })), (0, jsx_runtime_1.jsxs)("footer", { className: "chat-composer", children: [(0, jsx_runtime_1.jsxs)("div", { className: "composer-box", children: [(0, jsx_runtime_1.jsx)("textarea", { value: input, onChange: event => setInput(event.target.value), onKeyDown: event => {
                                                    if (event.key === "Enter" &&
                                                        !event.shiftKey) {
                                                        event.preventDefault();
                                                        sendMessage();
                                                    }
                                                }, placeholder: "Message EvolveAI...", disabled: loading || !selectedModel, rows: 3 }), (0, jsx_runtime_1.jsxs)("div", { className: "composer-footer", children: [(0, jsx_runtime_1.jsx)("span", { className: "composer-hint", children: "Shift + Enter for new line" }), (0, jsx_runtime_1.jsx)("button", { className: "send-button", onClick: sendMessage, disabled: loading ||
                                                            !input.trim() ||
                                                            !selectedModel, children: loading ? "Thinking..." : "Send ↑" })] })] }), (0, jsx_runtime_1.jsx)("p", { className: "chat-footer-note", children: "Running locally through Ollama" })] })] })] })] }));
}
//# sourceMappingURL=ChatPanel.js.map