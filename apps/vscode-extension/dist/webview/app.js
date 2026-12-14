"use strict";
var __importDefault = (this && this.__importDefault) || function (mod) {
    return (mod && mod.__esModule) ? mod : { "default": mod };
};
Object.defineProperty(exports, "__esModule", { value: true });
exports.default = App;
const jsx_runtime_1 = require("react/jsx-runtime");
const react_1 = require("react");
const HardwareDashboard_1 = __importDefault(require("./components/HardwareDashboard"));
const ChatPanel_1 = __importDefault(require("./components/ChatPanel"));
require("./styles/dashboard.css");
const vscode = acquireVsCodeApi();
function App() {
    const [activeView, setActiveView] = (0, react_1.useState)("chat");
    const [status, setStatus] = (0, react_1.useState)("Ready");
    const [hardware, setHardware] = (0, react_1.useState)(null);
    const [loading, setLoading] = (0, react_1.useState)(false);
    const [chatLoading, setChatLoading] = (0, react_1.useState)(false);
    const [messages, setMessages] = (0, react_1.useState)([]);
    const [conversations, setConversations] = (0, react_1.useState)([]);
    const [conversationSearchResults, setConversationSearchResults] = (0, react_1.useState)(null);
    const [activeConversationId, setActiveConversationId] = (0, react_1.useState)(null);
    const [conversationLoading, setConversationLoading] = (0, react_1.useState)(false);
    const [chatError, setChatError] = (0, react_1.useState)(null);
    const activeConversationIdRef = (0, react_1.useRef)(null);
    // Prevent an old conversation-list response from changing
    // the conversation currently being displayed.
    const initialConversationsLoadedRef = (0, react_1.useRef)(false);
    // Track whether a conversation is currently being created.
    const creatingConversationRef = (0, react_1.useRef)(false);
    // Track the active chat request.
    const activeChatRequestRef = (0, react_1.useRef)(null);
    const nextChatRequestRef = (0, react_1.useRef)(1);
    // Track conversation loading requests.
    const conversationLoadRequestRef = (0, react_1.useRef)(0);
    const [models, setModels] = (0, react_1.useState)([]);
    const [selectedModel, setSelectedModel] = (0, react_1.useState)("");
    const [modelsLoading, setModelsLoading] = (0, react_1.useState)(false);
    const [modelsError, setModelsError] = (0, react_1.useState)(null);
    const loadModels = () => {
        setModelsLoading(true);
        setModelsError(null);
        vscode.postMessage({
            command: "models"
        });
    };
    const refreshConversations = () => {
        vscode.postMessage({
            command: "conversations"
        });
    };
    const loadConversation = (conversationId) => {
        if (chatLoading)
            return;
        const requestId = ++conversationLoadRequestRef.current;
        activeConversationIdRef.current = conversationId;
        setActiveConversationId(conversationId);
        setMessages([]);
        setChatError(null);
        setConversationLoading(true);
        setConversationSearchResults(null);
        vscode.postMessage({
            command: "loadConversation",
            conversationId,
            requestId
        });
    };
    const createConversation = () => {
        if (chatLoading || creatingConversationRef.current)
            return;
        creatingConversationRef.current = true;
        // Clear the active conversation immediately.
        activeConversationIdRef.current = null;
        setActiveConversationId(null);
        setMessages([]);
        setChatError(null);
        setConversationLoading(true);
        setConversationSearchResults(null);
        vscode.postMessage({
            command: "createConversation"
        });
    };
    const newChat = () => {
        if (chatLoading || conversationLoading)
            return;
        setMessages([]);
        setChatError(null);
        setConversationSearchResults(null);
        createConversation();
    };
    const renameConversation = (conversationId, title) => {
        const trimmedTitle = title.trim();
        if (!trimmedTitle)
            return;
        vscode.postMessage({
            command: "renameConversation",
            conversationId,
            title: trimmedTitle
        });
    };
    const deleteConversation = (conversationId) => {
        vscode.postMessage({
            command: "deleteConversation",
            conversationId
        });
    };
    const searchConversations = (query) => {
        if (!query.trim()) {
            setConversationSearchResults(null);
            return;
        }
        vscode.postMessage({
            command: "searchConversations",
            query: query.trim()
        });
    };
    (0, react_1.useEffect)(() => {
        const handleMessage = (event) => {
            console.log("APP RECEIVED MESSAGE:", event.data);
            const message = event.data;
            if (!message || typeof message.command !== "string") {
                return;
            }
            // ----------------------------------------
            // HARDWARE
            // ----------------------------------------
            if (message.command === "scanResult") {
                setHardware(message.result);
                setStatus("Hardware scan completed");
                setLoading(false);
                return;
            }
            if (message.command === "streamTest") {
                console.log("STREAM TEST RECEIVED:", message.content);
            }
            // ----------------------------------------
            // MODELS
            // ----------------------------------------
            if (message.command === "modelsResult") {
                if (!Array.isArray(message.result)) {
                    setModelsError("Invalid model inventory response.");
                }
                else {
                    const availableModels = message.result;
                    setModels(availableModels);
                    setSelectedModel(previous => availableModels.some(model => model.name === previous)
                        ? previous
                        : availableModels[0]?.name ?? "");
                    setModelsError(availableModels.length === 0
                        ? "No installed Ollama models found."
                        : null);
                }
                setModelsLoading(false);
                return;
            }
            // ----------------------------------------
            // CHAT STREAMING
            // ----------------------------------------
            if (message.command === "chatChunk") {
                console.log(`[STREAM ${Date.now()}]`, "Conversation:", message.conversationId, "Content:", JSON.stringify(message.content));
                if (message.conversationId !==
                    activeConversationIdRef.current) {
                    console.warn("CHUNK REJECTED: ID mismatch");
                    return;
                }
                if (typeof message.content === "string") {
                    console.log("BEFORE STATE UPDATE:", message.content);
                    setMessages(previous => {
                        const updated = [...previous];
                        const last = updated[updated.length - 1];
                        if (last?.role === "assistant") {
                            updated[updated.length - 1] = {
                                ...last,
                                content: last.content + message.content
                            };
                        }
                        else {
                            updated.push({
                                role: "assistant",
                                content: message.content
                            });
                        }
                        console.log("AFTER STATE UPDATE:", updated[updated.length - 1].content.length);
                        return updated;
                    });
                }
            }
            // ----------------------------------------
            // CHAT COMPLETION
            // ----------------------------------------
            if (message.command === "chatResult") {
                if (message.conversationId !==
                    activeConversationIdRef.current) {
                    return;
                }
                const content = message.result?.content;
                if (typeof content !== "string") {
                    setChatError("Invalid chat response.");
                }
                else {
                    // Use the final backend response as the
                    // authoritative completed assistant message.
                    setMessages(previous => {
                        const updated = [...previous];
                        const last = updated[updated.length - 1];
                        if (last?.role === "assistant") {
                            updated[updated.length - 1] = {
                                role: "assistant",
                                content
                            };
                        }
                        else {
                            updated.push({
                                role: "assistant",
                                content
                            });
                        }
                        return updated;
                    });
                    refreshConversations();
                }
                activeChatRequestRef.current = null;
                setChatLoading(false);
                return;
            }
            // ----------------------------------------
            // CONVERSATION LIST
            // ----------------------------------------
            if (message.command === "conversationsResult") {
                const list = message.result?.conversations;
                if (!Array.isArray(list)) {
                    setStatus("Could not load conversations.");
                    return;
                }
                setConversations(list);
                // Only perform automatic selection during
                // the initial application load.
                if (!initialConversationsLoadedRef.current) {
                    initialConversationsLoadedRef.current = true;
                    if (list.length === 0) {
                        createConversation();
                    }
                    else {
                        loadConversation(list[0].id);
                    }
                    return;
                }
                // Do not allow a background list refresh to
                // change the active conversation.
                if (activeConversationIdRef.current !== null &&
                    !list.some((conversation) => conversation.id ===
                        activeConversationIdRef.current)) {
                    activeConversationIdRef.current = null;
                    setActiveConversationId(null);
                    setMessages([]);
                    setChatError(null);
                    if (list.length > 0) {
                        loadConversation(list[0].id);
                    }
                    else {
                        createConversation();
                    }
                }
                return;
            }
            // ----------------------------------------
            // CONVERSATION CREATED
            // ----------------------------------------
            if (message.command === "conversationCreated") {
                const conversation = message.result?.conversation;
                creatingConversationRef.current = false;
                if (!conversation) {
                    setConversationLoading(false);
                    setStatus("Could not create conversation.");
                    return;
                }
                activeConversationIdRef.current = conversation.id;
                setActiveConversationId(conversation.id);
                setConversations(previous => [
                    conversation,
                    ...previous.filter(item => item.id !== conversation.id)
                ]);
                setMessages([]);
                setChatError(null);
                setConversationSearchResults(null);
                setConversationLoading(false);
                refreshConversations();
                return;
            }
            // ----------------------------------------
            // CONVERSATION LOADED
            // ----------------------------------------
            if (message.command === "conversationLoaded") {
                // Ignore responses belonging to a conversation
                // that is no longer selected.
                if (message.conversationId !==
                    activeConversationIdRef.current) {
                    return;
                }
                const conversation = message.result?.conversation;
                const loadedMessages = message.result?.messages;
                if (!conversation || !Array.isArray(loadedMessages)) {
                    setConversationLoading(false);
                    setChatError("Could not load conversation.");
                    return;
                }
                setMessages(loadedMessages.map((item) => ({
                    role: item.role,
                    content: item.content
                })));
                setChatError(null);
                setConversationLoading(false);
                return;
            }
            // ----------------------------------------
            // CONVERSATION RENAMED
            // ----------------------------------------
            if (message.command === "conversationRenamed") {
                const renamed = message.result?.conversation;
                if (renamed) {
                    setConversations(previous => previous.map(item => item.id === renamed.id
                        ? renamed
                        : item));
                }
                refreshConversations();
                return;
            }
            // ----------------------------------------
            // CONVERSATION DELETED
            // ----------------------------------------
            if (message.command === "conversationDeleted") {
                const deletedId = message.conversationId;
                // Update the UI immediately.
                setConversations(previous => previous.filter(item => item.id !== deletedId));
                setConversationSearchResults(previous => previous
                    ? previous.filter(item => item.id !== deletedId)
                    : null);
                if (deletedId === activeConversationIdRef.current) {
                    activeConversationIdRef.current = null;
                    setActiveConversationId(null);
                    setMessages([]);
                    setChatError(null);
                }
                // Fetch the authoritative list.
                refreshConversations();
                return;
            }
            // ----------------------------------------
            // CONVERSATION SEARCH
            // ----------------------------------------
            if (message.command === "conversationSearchResult") {
                const results = message.result?.conversations;
                setConversationSearchResults(Array.isArray(results) ? results : []);
                return;
            }
            // ----------------------------------------
            // ERRORS
            // ----------------------------------------
            if (message.command === "error") {
                const operation = message.operation;
                const errorMessage = message.message ?? "An unexpected error occurred.";
                if (operation === "loadConversation" ||
                    operation === "createConversation") {
                    creatingConversationRef.current = false;
                    setConversationLoading(false);
                }
                if (operation === "chat") {
                    setChatError(errorMessage);
                    activeChatRequestRef.current = null;
                    setChatLoading(false);
                }
                else if (operation === "models") {
                    setModelsError(errorMessage);
                    setModelsLoading(false);
                }
                else {
                    setStatus(`Error: ${errorMessage}`);
                    setLoading(false);
                }
                return;
            }
        };
        window.addEventListener("message", handleMessage);
        console.log("APP MESSAGE LISTENER REGISTERED");
        vscode.postMessage({
            command: "webviewReady"
        });
        loadModels();
        refreshConversations();
        return () => {
            window.removeEventListener("message", handleMessage);
        };
    }, []);
    // ----------------------------------------
    // HARDWARE SCAN
    // ----------------------------------------
    const scanHardware = () => {
        setLoading(true);
        setStatus("Scanning hardware...");
        vscode.postMessage({
            command: "scan"
        });
    };
    // ----------------------------------------
    // SEND CHAT
    // ----------------------------------------
    const sendChat = (model, updatedMessages, priorities) => {
        const conversationId = activeConversationIdRef.current;
        if (conversationId === null) {
            setChatError("Please wait for a conversation to be created.");
            return;
        }
        const requestId = nextChatRequestRef.current++;
        activeChatRequestRef.current = requestId;
        setMessages(updatedMessages);
        setChatError(null);
        setChatLoading(true);
        vscode.postMessage({
            command: "chat",
            conversationId,
            model,
            messages: updatedMessages,
            priorities
        });
    };
    // ----------------------------------------
    // RENDER
    // ----------------------------------------
    return ((0, jsx_runtime_1.jsxs)("main", { children: [(0, jsx_runtime_1.jsxs)("nav", { className: "evolve-navigation", children: [(0, jsx_runtime_1.jsx)("button", { className: activeView === "chat" ? "active" : "", onClick: () => setActiveView("chat"), children: "AI Chat" }), (0, jsx_runtime_1.jsx)("button", { className: activeView === "hardware" ? "active" : "", onClick: () => setActiveView("hardware"), children: "Hardware" })] }), activeView === "chat" && ((0, jsx_runtime_1.jsx)(ChatPanel_1.default, { messages: messages, onSend: sendChat, loading: chatLoading || conversationLoading, error: chatError, models: models, selectedModel: selectedModel, onModelChange: setSelectedModel, onRefreshModels: loadModels, modelsLoading: modelsLoading, modelsError: modelsError, onNewChat: newChat, conversations: conversations, activeConversationId: activeConversationId, conversationLoading: conversationLoading, onSelectConversation: loadConversation, onRenameConversation: renameConversation, onDeleteConversation: deleteConversation, onSearchConversations: searchConversations, conversationSearchResults: conversationSearchResults ?? [] })), activeView === "hardware" && (hardware ? ((0, jsx_runtime_1.jsx)(HardwareDashboard_1.default, { hardware: hardware, onRefresh: scanHardware, loading: loading })) : ((0, jsx_runtime_1.jsxs)("div", { style: { padding: 16 }, children: [(0, jsx_runtime_1.jsx)("h1", { children: "EvolveAI Hardware" }), (0, jsx_runtime_1.jsx)("p", { children: status }), (0, jsx_runtime_1.jsx)("button", { onClick: scanHardware, disabled: loading, children: loading
                            ? "Scanning..."
                            : "Scan Hardware" })] }))), activeView === "hardware" && hardware && ((0, jsx_runtime_1.jsx)("p", { style: { padding: "0 12px" }, children: status }))] }));
}
//# sourceMappingURL=App.js.map