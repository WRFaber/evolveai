
import React, { useEffect, useRef, useState } from "react";
import HardwareDashboard from "./components/HardwareDashboard";
import ChatPanel from "./components/ChatPanel";
import type {
    HardwareProfile,
    Conversation
} from "./types";
import "./styles/dashboard.css";
import type { ContextItem, ContextPriority, ContextStats } from "./types";

declare function acquireVsCodeApi(): {
    postMessage(message: unknown): void;
    getState(): unknown;
    setState(state: unknown): void;
};

const vscode = acquireVsCodeApi();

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

type View = "chat" | "hardware";

export default function App() {
    const [activeView, setActiveView] = useState<View>("chat");
    const [status, setStatus] = useState("Ready");

    const [hardware, setHardware] =
        useState<HardwareProfile | null>(null);

    const [loading, setLoading] = useState(false);
    const [chatLoading, setChatLoading] = useState(false);

    const [messages, setMessages] = useState<ChatMessage[]>([]);
    const [conversations, setConversations] = useState<Conversation[]>([]);
    const [conversationSearchResults, setConversationSearchResults] =
        useState<Conversation[] | null>(null);

    const [activeConversationId, setActiveConversationId] =
        useState<number | null>(null);

    const [conversationLoading, setConversationLoading] = useState(false);
    const [chatError, setChatError] = useState<string | null>(null);

    const activeConversationIdRef = useRef<number | null>(null);

    // Prevent an old conversation-list response from changing
    // the conversation currently being displayed.
    const initialConversationsLoadedRef = useRef(false);

    // Track whether a conversation is currently being created.
    const creatingConversationRef = useRef(false);

    // Track the active chat request.
    const activeChatRequestRef = useRef<number | null>(null);
    const nextChatRequestRef = useRef(1);

    // Track conversation loading requests.
    const conversationLoadRequestRef = useRef(0);
    const defaultModelRef = useRef("");

    const [models, setModels] = useState<LocalModel[]>([]);
    const [selectedModel, setSelectedModel] = useState("");
    const [modelsLoading, setModelsLoading] = useState(false);
    const [modelsError, setModelsError] = useState<string | null>(null);
    const [contextItems, setContextItems] = useState<ContextItem[]>([]);
    const [contextStats, setContextStats] = useState<ContextStats | null>(null);

    const loadModels = () => {
        setModelsLoading(true);
        setModelsError(null);

        vscode.postMessage({ command: "settings" });

        vscode.postMessage({
            command: "models"
        });
    };

    const refreshConversations = () => {
        vscode.postMessage({
            command: "conversations"
        });
    };

    const loadConversation = (conversationId: number) => {
        if (chatLoading) return;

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

    const refreshContextItems = (conversationId: number) => {
        vscode.postMessage({
            command: "loadContextItems",
            conversationId
        });
    };

    const summarizeConversation = () => {
        const conversationId = activeConversationIdRef.current;

        if (conversationId === null || !selectedModel || chatLoading) return;

        setChatError(null);
        setChatLoading(true);

        vscode.postMessage({
            command: "summarizeConversation",
            conversationId,
            model: selectedModel
        });
    };

    const importDocuments = () => {
        const conversationId = activeConversationIdRef.current;

        if (conversationId === null || chatLoading) return;

        setChatError(null);

        vscode.postMessage({
            command: "importDocument",
            conversationId
        });
    };

    const setPriority = (itemId: number, priority: ContextPriority) => {
        const conversationId = activeConversationIdRef.current;

        if (conversationId === null) return;

        vscode.postMessage({
            command: "updateContextPriority",
            conversationId,
            itemId,
            priority
        });
    };

    const createConversation = () => {
        if (chatLoading || creatingConversationRef.current) return;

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
        if (chatLoading || conversationLoading) return;

        setMessages([]);
        setChatError(null);
        setConversationSearchResults(null);

        createConversation();
    };

    const renameConversation = (
        conversationId: number,
        title: string
    ) => {
        const trimmedTitle = title.trim();

        if (!trimmedTitle) return;

        vscode.postMessage({
            command: "renameConversation",
            conversationId,
            title: trimmedTitle
        });
    };

    const deleteConversation = (conversationId: number) => {
        vscode.postMessage({
            command: "deleteConversation",
            conversationId
        });
    };

    const searchConversations = (query: string) => {
        if (!query.trim()) {
            setConversationSearchResults(null);
            return;
        }

        vscode.postMessage({
            command: "searchConversations",
            query: query.trim()
        });
    };


    useEffect(() => {
        setContextItems([]);
        setContextStats(null);

        if (activeConversationId !== null) {
            refreshContextItems(activeConversationId);
        }
    }, [activeConversationId]);

    useEffect(() => {
        const handleMessage = (event: MessageEvent) => {
            const message = event.data;

            if (!message || typeof message.command !== "string") {
                return;
            }

            // ----------------------------------------
            // HARDWARE
            // ----------------------------------------

            if (message.command === "scanResult") {
                setHardware(message.result as HardwareProfile);
                setStatus("Hardware scan completed");
                setLoading(false);
                return;
            }

            if (message.command === "settingsResult") {
                defaultModelRef.current =
                    typeof message.defaultModel === "string"
                        ? message.defaultModel
                        : "";

                return;
            }

            // ----------------------------------------
            // MODELS
            // ----------------------------------------

            if (message.command === "modelsResult") {
                if (!Array.isArray(message.result)) {
                    setModelsError(
                        "Invalid model inventory response."
                    );
                } else {
                    const availableModels =
                        message.result as LocalModel[];

                    setModels(availableModels);

                    setSelectedModel(previous =>
                        availableModels.some(model => model.name === previous)
                            ? previous
                            : availableModels.find(
                                model => model.name === defaultModelRef.current
                            )?.name ?? availableModels[0]?.name ?? ""
                    );

                    setModelsError(
                        availableModels.length === 0
                            ? "No installed Ollama models found."
                            : null
                    );
                }

                setModelsLoading(false);
                return;
            }

            if (message.command === "documentsImported") {
                const results = Array.isArray(message.results) ? message.results : [];
                const failures = results
                    .filter((entry: any) => entry.error)
                    .map((entry: any) => String(entry.error));
                const imported = results.length - failures.length;

                if (failures.length > 0) {
                    setChatError(failures.join(" "));
                }

                if (imported > 0 && message.conversationId === activeConversationIdRef.current) {
                    const requestId = ++conversationLoadRequestRef.current;

                    setMessages([]);
                    setConversationLoading(true);

                    vscode.postMessage({
                        command: "loadConversation",
                        conversationId: message.conversationId,
                        requestId
                    });

                    refreshContextItems(message.conversationId);
                }

                return;
            }

            if (message.command === "summaryResult") {
                setChatLoading(false);

                const created = message.result?.conversation;

                if (message.result?.error || !created) {
                    setChatError(String(message.result?.error ?? "Summary failed."));
                    return;
                }

                const requestId = ++conversationLoadRequestRef.current;

                activeConversationIdRef.current = created.id;
                setActiveConversationId(created.id);
                setMessages([]);
                setChatError(null);
                setConversationLoading(true);
                setConversationSearchResults(null);

                vscode.postMessage({ command: "conversations" });
                vscode.postMessage({
                    command: "loadConversation",
                    conversationId: created.id,
                    requestId
                });

                return;
            }

            if (message.command === "contextItemsResult") {
                if (message.conversationId !== activeConversationIdRef.current) {
                    return;
                }

                setContextItems(
                    Array.isArray(message.result?.items)
                        ? message.result.items
                        : []
                );

                return;
            }

            if (message.command === "contextPriorityUpdated") {
                if (message.result?.error) {
                    setChatError(String(message.result.error));
                    return;
                }

                setContextItems(previous =>
                    previous.map(item =>
                        item.id === message.itemId
                            ? { ...item, priority: message.priority }
                            : item
                    )
                );

                return;
            }

            // ----------------------------------------
            // CHAT STREAMING
            // ----------------------------------------

            if (message.command === "chatChunk") {
                if (
                    message.conversationId !==
                    activeConversationIdRef.current
                ) {
                    return;
                }

                if (typeof message.content !== "string") {
                    return;
                }

                setMessages(previous => {
                    const updated = [...previous];
                    const last = updated[updated.length - 1];

                    if (last?.role === "assistant") {
                        updated[updated.length - 1] = {
                            ...last,
                            content: last.content + message.content
                        };
                    } else {
                        updated.push({
                            role: "assistant",
                            content: message.content
                        });
                    }

                    return updated;
                });

                return;
            }

            // ----------------------------------------
            // CHAT COMPLETION
            // ----------------------------------------

            if (message.command === "chatResult") {
                if (
                    message.conversationId !==
                    activeConversationIdRef.current
                ) {
                    return;
                }

                const content = message.result?.content;

                if (message.result?.context) {
                    setContextStats(message.result.context);
                }

                refreshContextItems(message.conversationId);

                if (typeof content !== "string") {
                    setChatError("Invalid chat response.");
                } else {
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
                        } else {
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
                    } else {
                        loadConversation(list[0].id);
                    }

                    return;
                }

                // Do not allow a background list refresh to
                // change the active conversation.
                if (
                    activeConversationIdRef.current !== null &&
                    !list.some(
                        (conversation: Conversation) =>
                            conversation.id ===
                            activeConversationIdRef.current
                    )
                ) {
                    activeConversationIdRef.current = null;
                    setActiveConversationId(null);
                    setMessages([]);
                    setChatError(null);

                    if (list.length > 0) {
                        loadConversation(list[0].id);
                    } else {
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
                    ...previous.filter(
                        item => item.id !== conversation.id
                    )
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
                if (
                    message.conversationId !==
                    activeConversationIdRef.current
                ) {
                    return;
                }

                const conversation = message.result?.conversation;
                const loadedMessages = message.result?.messages;

                if (!conversation || !Array.isArray(loadedMessages)) {
                    setConversationLoading(false);
                    setChatError("Could not load conversation.");
                    return;
                }

                setMessages(
                    loadedMessages.map((item: any) => ({
                        role: item.role,
                        content: item.content
                    }))
                );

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
                    setConversations(previous =>
                        previous.map(item =>
                            item.id === renamed.id
                                ? renamed
                                : item
                        )
                    );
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
                setConversations(previous =>
                    previous.filter(
                        item => item.id !== deletedId
                    )
                );

                setConversationSearchResults(previous =>
                    previous
                        ? previous.filter(
                            item => item.id !== deletedId
                        )
                        : null
                );

                if (
                    deletedId === activeConversationIdRef.current
                ) {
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

                setConversationSearchResults(
                    Array.isArray(results) ? results : []
                );

                return;
            }

            // ----------------------------------------
            // ERRORS
            // ----------------------------------------

            if (message.command === "error") {
                const operation = message.operation;
                const errorMessage =
                    message.message ?? "An unexpected error occurred.";

                if (
                    operation === "loadConversation" ||
                    operation === "createConversation"
                ) {
                    creatingConversationRef.current = false;
                    setConversationLoading(false);
                }

                if (operation === "chat") {
                    setChatError(errorMessage);
                    activeChatRequestRef.current = null;
                    setChatLoading(false);
                } else if (operation === "models") {
                    setModelsError(errorMessage);
                    setModelsLoading(false);
                } else {
                    setStatus(`Error: ${errorMessage}`);
                    setLoading(false);
                }

                return;
            }
        };

        window.addEventListener("message", handleMessage);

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

    const sendChat = (
        model: string,
        updatedMessages: ChatMessage[],
        priorities: number[]
    ) => {
        const conversationId = activeConversationIdRef.current;

        if (conversationId === null) {
            setChatError(
                "Please wait for a conversation to be created."
            );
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

    return (
        <main>
            <nav className="evolve-navigation">
                <button
                    className={activeView === "chat" ? "active" : ""}
                    onClick={() => setActiveView("chat")}
                >
                    AI Chat
                </button>

                <button
                    className={activeView === "hardware" ? "active" : ""}
                    onClick={() => setActiveView("hardware")}
                >
                    Self-Improvement
                </button>
            </nav>

            {activeView === "chat" && (
                <ChatPanel
                    messages={messages}
                    onSend={sendChat}
                    loading={chatLoading || conversationLoading}
                    error={chatError}
                    models={models}
                    selectedModel={selectedModel}
                    onModelChange={setSelectedModel}
                    onRefreshModels={loadModels}
                    modelsLoading={modelsLoading}
                    modelsError={modelsError}
                    onNewChat={newChat}
                    conversations={conversations}
                    activeConversationId={activeConversationId}
                    conversationLoading={conversationLoading}
                    onSelectConversation={loadConversation}
                    onRenameConversation={renameConversation}
                    onDeleteConversation={deleteConversation}
                    onSearchConversations={searchConversations}
                    conversationSearchResults={
                        conversationSearchResults ?? []
                    }
                    contextItems={contextItems}
                    contextStats={contextStats}
                    onSetPriority={setPriority}
                    onSummarize={summarizeConversation}
                    onImportDocuments={importDocuments}
                />
            )}

            {activeView === "hardware" && (
                hardware ? (
                    <HardwareDashboard
                        hardware={hardware}
                        onRefresh={scanHardware}
                        loading={loading}
                    />
                ) : (
                    <div style={{ padding: 16 }}>
                        <h1>EvolveAI Hardware</h1>
                        <p>{status}</p>

                        <button
                            onClick={scanHardware}
                            disabled={loading}
                        >
                            {loading
                                ? "Scanning..."
                                : "Scan Hardware"}
                        </button>
                    </div>
                )
            )}

            {activeView === "hardware" && hardware && (
                <p style={{ padding: "0 12px" }}>
                    {status}
                </p>
            )}
        </main>
    );
}
