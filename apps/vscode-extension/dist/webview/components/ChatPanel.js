"use strict";
Object.defineProperty(exports, "__esModule", { value: true });
exports.default = ChatPanel;
const jsx_runtime_1 = require("react/jsx-runtime");
const react_1 = require("react");
require("../styles/chat.css");
function ChatPanel({ onSend, messages, loading, error, models, selectedModel, onModelChange, onRefreshModels, modelsLoading, modelsError, onNewChat }) {
    const [input, setInput] = (0, react_1.useState)("");
    const [sidebarOpen, setSidebarOpen] = (0, react_1.useState)(false);
    const [contextOpen, setContextOpen] = (0, react_1.useState)(false);
    const [search, setSearch] = (0, react_1.useState)("");
    const [searchOpen, setSearchOpen] = (0, react_1.useState)(false);
    const [priorities, setPriorities] = (0, react_1.useState)({});
    const [contextNotice, setContextNotice] = (0, react_1.useState)("");
    const filteredMessages = (0, react_1.useMemo)(() => {
        return messages
            .map((message, index) => ({
            ...message,
            originalIndex: index
        }))
            .filter(message => message.content.toLowerCase().includes(search.trim().toLowerCase()));
    }, [messages, search]);
    const highPriorityCount = Object.values(priorities)
        .filter(priority => priority === "high").length;
    const sendMessage = () => {
        const content = input.trim();
        if (!content || !selectedModel || loading)
            return;
        const updatedMessages = [
            ...messages,
            { role: "user", content }
        ];
        setInput("");
        onSend(selectedModel, updatedMessages);
    };
    const startNewChat = () => {
        if (loading)
            return;
        setInput("");
        setSearch("");
        setPriorities({});
        setContextNotice("");
        setContextOpen(false);
        onNewChat();
    };
    const togglePriority = (index) => {
        setPriorities(previous => ({
            ...previous,
            [index]: previous[index] === "high"
                ? "normal"
                : "high"
        }));
    };
    const handleRecompress = () => {
        setContextNotice("Context Engine integration is pending. Priority selections are retained locally.");
    };
    return ((0, jsx_runtime_1.jsxs)("div", { className: "chat-workspace", children: [(0, jsx_runtime_1.jsxs)("header", { className: "workspace-header", children: [(0, jsx_runtime_1.jsxs)("div", { className: "header-left", children: [(0, jsx_runtime_1.jsx)("button", { className: "icon-button", onClick: () => setSidebarOpen(!sidebarOpen), title: "Toggle sidebar", "aria-label": "Toggle conversation sidebar", children: "\u2630" }), (0, jsx_runtime_1.jsx)("div", { className: "brand-icon", children: "E" }), (0, jsx_runtime_1.jsxs)("div", { className: "brand-text", children: [(0, jsx_runtime_1.jsx)("h1", { children: "EvolveAI" }), (0, jsx_runtime_1.jsx)("span", { children: "Local intelligence. Your environment." })] })] }), (0, jsx_runtime_1.jsxs)("div", { className: "header-actions", children: [(0, jsx_runtime_1.jsx)("button", { className: "icon-button", onClick: () => setSearchOpen(!searchOpen), disabled: messages.length === 0, children: "Search" }), (0, jsx_runtime_1.jsx)("button", { className: "new-chat-button", onClick: startNewChat, disabled: loading, children: "+ New chat" })] })] }), searchOpen && ((0, jsx_runtime_1.jsxs)("div", { className: "search-bar", children: [(0, jsx_runtime_1.jsx)("input", { autoFocus: true, value: search, onChange: event => setSearch(event.target.value), placeholder: "Search current conversation..." }), (0, jsx_runtime_1.jsx)("button", { onClick: () => {
                            setSearch("");
                            setSearchOpen(false);
                        }, children: "Close" })] })), (0, jsx_runtime_1.jsxs)("section", { className: "context-card", children: [(0, jsx_runtime_1.jsxs)("button", { className: "context-overview", onClick: () => setContextOpen(!contextOpen), "aria-expanded": contextOpen, children: [(0, jsx_runtime_1.jsxs)("div", { className: "context-top", children: [(0, jsx_runtime_1.jsxs)("div", { className: "context-title", children: [(0, jsx_runtime_1.jsx)("span", { className: "context-icon", children: "\u25C8" }), (0, jsx_runtime_1.jsxs)("div", { children: [(0, jsx_runtime_1.jsx)("strong", { children: "Context Window" }), (0, jsx_runtime_1.jsx)("small", { children: "Context Engine" })] })] }), (0, jsx_runtime_1.jsxs)("div", { className: "context-summary", children: [(0, jsx_runtime_1.jsx)("strong", { children: "Not connected" }), (0, jsx_runtime_1.jsxs)("span", { children: [messages.length, " messages \u00B7 Usage pending"] })] }), (0, jsx_runtime_1.jsx)("span", { className: "context-chevron", children: contextOpen ? "⌃" : "⌄" })] }), (0, jsx_runtime_1.jsx)("div", { className: "context-progress", children: (0, jsx_runtime_1.jsx)("div", { className: "context-progress-fill" }) }), (0, jsx_runtime_1.jsxs)("div", { className: "context-bottom", children: [(0, jsx_runtime_1.jsx)("span", { children: "Context usage unavailable" }), (0, jsx_runtime_1.jsxs)("span", { children: [highPriorityCount, " priority items"] })] })] }), contextOpen && ((0, jsx_runtime_1.jsxs)("div", { className: "context-expanded", children: [(0, jsx_runtime_1.jsxs)("div", { className: "context-section-heading", children: [(0, jsx_runtime_1.jsxs)("div", { children: [(0, jsx_runtime_1.jsx)("h3", { children: "Context Management" }), (0, jsx_runtime_1.jsx)("p", { children: "Control what matters most to the model." })] }), (0, jsx_runtime_1.jsx)("span", { className: "pending-label", children: "NOT CONNECTED" })] }), (0, jsx_runtime_1.jsxs)("div", { className: "context-stats", children: [(0, jsx_runtime_1.jsxs)("div", { className: "context-stat", children: [(0, jsx_runtime_1.jsx)("span", { children: "Messages" }), (0, jsx_runtime_1.jsx)("strong", { children: messages.length })] }), (0, jsx_runtime_1.jsxs)("div", { className: "context-stat", children: [(0, jsx_runtime_1.jsx)("span", { children: "Prioritized" }), (0, jsx_runtime_1.jsx)("strong", { children: highPriorityCount })] }), (0, jsx_runtime_1.jsxs)("div", { className: "context-stat", children: [(0, jsx_runtime_1.jsx)("span", { children: "Files" }), (0, jsx_runtime_1.jsx)("strong", { children: "0" })] })] }), (0, jsx_runtime_1.jsx)("div", { className: "context-divider" }), (0, jsx_runtime_1.jsx)("div", { className: "context-section-heading", children: (0, jsx_runtime_1.jsxs)("div", { children: [(0, jsx_runtime_1.jsx)("h3", { children: "Conversation priorities" }), (0, jsx_runtime_1.jsx)("p", { children: "Mark important messages to preserve." })] }) }), (0, jsx_runtime_1.jsxs)("div", { className: "priority-list", children: [messages.length === 0 && ((0, jsx_runtime_1.jsx)("p", { className: "muted-text", children: "Messages will appear here when you start chatting." })), messages.map((message, index) => ((0, jsx_runtime_1.jsxs)("div", { className: "priority-item", children: [(0, jsx_runtime_1.jsxs)("div", { className: "priority-message", children: [(0, jsx_runtime_1.jsx)("span", { className: "priority-role", children: message.role === "user"
                                                            ? "YOU"
                                                            : "EVOLVEAI" }), (0, jsx_runtime_1.jsx)("span", { className: "priority-content", children: message.content })] }), (0, jsx_runtime_1.jsx)("button", { className: `priority-button ${priorities[index] === "high"
                                                    ? "priority-active"
                                                    : ""}`, onClick: () => togglePriority(index), children: priorities[index] === "high"
                                                    ? "★ Important"
                                                    : "☆ Prioritize" })] }, index)))] }), (0, jsx_runtime_1.jsx)("div", { className: "context-divider" }), (0, jsx_runtime_1.jsx)("div", { className: "context-section-heading", children: (0, jsx_runtime_1.jsxs)("div", { children: [(0, jsx_runtime_1.jsx)("h3", { children: "Context files" }), (0, jsx_runtime_1.jsx)("p", { children: "Files selected for future context injection." })] }) }), (0, jsx_runtime_1.jsxs)("div", { className: "context-files-empty", children: [(0, jsx_runtime_1.jsx)("span", { children: "\u25C7" }), (0, jsx_runtime_1.jsx)("p", { children: "No files attached to context." }), (0, jsx_runtime_1.jsx)("small", { children: "Workspace file integration is pending." })] }), contextNotice && ((0, jsx_runtime_1.jsx)("div", { className: "context-notice", children: contextNotice })), (0, jsx_runtime_1.jsx)("div", { className: "context-actions", children: (0, jsx_runtime_1.jsx)("button", { className: "recompress-button", onClick: handleRecompress, children: "\u21BB Recompress Context" }) })] }))] }), (0, jsx_runtime_1.jsxs)("div", { className: "workspace-body", children: [sidebarOpen && ((0, jsx_runtime_1.jsxs)("aside", { className: "conversation-sidebar", children: [(0, jsx_runtime_1.jsxs)("div", { className: "sidebar-heading", children: [(0, jsx_runtime_1.jsx)("span", { children: "WORKSPACE" }), (0, jsx_runtime_1.jsx)("button", { className: "sidebar-close", onClick: () => setSidebarOpen(false), children: "\u00D7" })] }), (0, jsx_runtime_1.jsx)("button", { className: "sidebar-new-chat", onClick: startNewChat, disabled: loading, children: "+ New conversation" }), (0, jsx_runtime_1.jsx)("div", { className: "sidebar-section-label", children: "CURRENT CONVERSATION" }), (0, jsx_runtime_1.jsxs)("div", { className: "sidebar-conversation active", children: [(0, jsx_runtime_1.jsx)("span", { className: "conversation-indicator" }), (0, jsx_runtime_1.jsxs)("div", { children: [(0, jsx_runtime_1.jsx)("strong", { children: "Current chat" }), (0, jsx_runtime_1.jsxs)("small", { children: [messages.length, " messages"] })] })] }), (0, jsx_runtime_1.jsxs)("div", { className: "sidebar-footer", children: [(0, jsx_runtime_1.jsx)("span", { className: "connection-indicator" }), "Local Ollama connection"] })] })), (0, jsx_runtime_1.jsxs)("main", { className: "chat-main", children: [modelsError && ((0, jsx_runtime_1.jsx)("div", { className: "chat-notice", role: "alert", children: modelsError })), (0, jsx_runtime_1.jsxs)("div", { className: "model-toolbar", children: [(0, jsx_runtime_1.jsxs)("div", { className: "model-selector", children: [(0, jsx_runtime_1.jsx)("label", { htmlFor: "model-select", children: "ACTIVE MODEL" }), (0, jsx_runtime_1.jsxs)("select", { id: "model-select", value: selectedModel, onChange: event => onModelChange(event.target.value), disabled: loading || modelsLoading, children: [models.length === 0 && ((0, jsx_runtime_1.jsx)("option", { value: "", children: "No models available" })), models.map(model => ((0, jsx_runtime_1.jsxs)("option", { value: model.name, children: [model.name, model.parameter_size
                                                                ? ` · ${model.parameter_size}`
                                                                : ""] }, model.model_id)))] })] }), (0, jsx_runtime_1.jsx)("button", { className: "model-refresh", onClick: onRefreshModels, disabled: modelsLoading || loading, title: "Refresh installed models", children: modelsLoading ? "Loading..." : "↻" })] }), (0, jsx_runtime_1.jsxs)("section", { className: "chat-messages", children: [messages.length === 0 && ((0, jsx_runtime_1.jsxs)("div", { className: "chat-empty", children: [(0, jsx_runtime_1.jsx)("div", { className: "chat-empty-icon", children: "E" }), (0, jsx_runtime_1.jsx)("h2", { children: "Welcome to EvolveAI" }), (0, jsx_runtime_1.jsx)("p", { children: "Your local AI development assistant. Start a conversation to get going." }), (0, jsx_runtime_1.jsxs)("div", { className: "chat-empty-hint", children: [(0, jsx_runtime_1.jsx)("span", { children: "LOCAL" }), (0, jsx_runtime_1.jsx)("span", { children: "PRIVATE" }), (0, jsx_runtime_1.jsx)("span", { children: "MODEL POWERED" })] })] })), filteredMessages.length === 0 &&
                                        messages.length > 0 && ((0, jsx_runtime_1.jsx)("div", { className: "chat-empty", children: (0, jsx_runtime_1.jsx)("p", { children: "No matching messages found." }) })), filteredMessages.map(message => ((0, jsx_runtime_1.jsxs)("article", { className: `chat-message ${message.role}`, children: [(0, jsx_runtime_1.jsx)("div", { className: "message-avatar", children: message.role === "user" ? "Y" : "E" }), (0, jsx_runtime_1.jsxs)("div", { className: "message-body", children: [(0, jsx_runtime_1.jsxs)("div", { className: "message-meta", children: [(0, jsx_runtime_1.jsx)("span", { children: message.role === "user"
                                                                    ? "You"
                                                                    : "EvolveAI" }), (0, jsx_runtime_1.jsx)("span", { className: "message-role-label", children: message.role === "user"
                                                                    ? "USER"
                                                                    : "ASSISTANT" })] }), (0, jsx_runtime_1.jsx)("div", { className: "message-bubble", children: message.content })] })] }, message.originalIndex))), loading && ((0, jsx_runtime_1.jsxs)("article", { className: "chat-message assistant", children: [(0, jsx_runtime_1.jsx)("div", { className: "message-avatar", children: "E" }), (0, jsx_runtime_1.jsxs)("div", { className: "message-body", children: [(0, jsx_runtime_1.jsx)("div", { className: "message-meta", children: (0, jsx_runtime_1.jsx)("span", { children: "EvolveAI" }) }), (0, jsx_runtime_1.jsxs)("div", { className: "message-bubble thinking", children: [(0, jsx_runtime_1.jsx)("span", { className: "thinking-dot" }), (0, jsx_runtime_1.jsx)("span", { className: "thinking-dot" }), (0, jsx_runtime_1.jsx)("span", { className: "thinking-dot" })] })] })] }))] }), error && ((0, jsx_runtime_1.jsx)("div", { className: "chat-error", role: "alert", children: error })), (0, jsx_runtime_1.jsxs)("footer", { className: "chat-composer", children: [(0, jsx_runtime_1.jsxs)("div", { className: "composer-box", children: [(0, jsx_runtime_1.jsx)("textarea", { value: input, onChange: event => setInput(event.target.value), onKeyDown: event => {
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