
import React, { useEffect, useState } from "react";
import HardwareDashboard from "./components/HardwareDashboard";
import ChatPanel from "./components/ChatPanel";
import type { HardwareProfile } from "./types";
import "./styles/dashboard.css";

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
    const [chatError, setChatError] = useState<string | null>(null);

    const [models, setModels] = useState<LocalModel[]>([]);
    const [selectedModel, setSelectedModel] = useState("");
    const [modelsLoading, setModelsLoading] = useState(false);
    const [modelsError, setModelsError] = useState<string | null>(null);

    const loadModels = () => {
        setModelsLoading(true);
        setModelsError(null);
        vscode.postMessage({ command: "models" });
    };

    useEffect(() => {
        const handleMessage = (event: MessageEvent) => {
            const message = event.data;

            if (message.command === "scanResult") {
                setHardware(message.result as HardwareProfile);
                setStatus("Hardware scan completed");
                setLoading(false);
            }

            if (message.command === "modelsResult") {
                if (!Array.isArray(message.result)) {
                    setModelsError("Invalid model inventory response.");
                } else {
                    const availableModels =
                        message.result as LocalModel[];

                    setModels(availableModels);

                    setSelectedModel(previous =>
                        availableModels.some(
                            model => model.name === previous
                        )
                            ? previous
                            : availableModels[0]?.name ?? ""
                    );

                    setModelsError(
                        availableModels.length === 0
                            ? "No installed Ollama models found."
                            : null
                    );
                }

                setModelsLoading(false);
            }

            if (message.command === "chatResult") {
                const content = message.result?.content;

                if (typeof content !== "string") {
                    setChatError("Invalid chat response.");
                } else {
                    setMessages(previous => [
                        ...previous,
                        {
                            role: "assistant",
                            content
                        }
                    ]);
                }

                setChatLoading(false);
            }

            if (message.command === "error") {
                if (message.operation === "chat") {
                    setChatError(message.message);
                    setChatLoading(false);
                } else if (message.operation === "models") {
                    setModelsError(message.message);
                    setModelsLoading(false);
                } else {
                    setStatus(`Error: ${message.message}`);
                    setLoading(false);
                }
            }
        };

        window.addEventListener("message", handleMessage);

        loadModels();

        return () => {
            window.removeEventListener("message", handleMessage);
        };
    }, []);

    const scanHardware = () => {
        setLoading(true);
        setStatus("Scanning hardware...");
        vscode.postMessage({ command: "scan" });
    };

    const sendChat = (
        model: string,
        updatedMessages: ChatMessage[]
    ) => {
        setMessages(updatedMessages);
        setChatError(null);
        setChatLoading(true);

        vscode.postMessage({
            command: "chat",
            model,
            messages: updatedMessages
        });
    };


    const newChat = () => {
        if (chatLoading) return;

        setMessages([]);
        setChatError(null);
    };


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
                    Hardware
                </button>
            </nav>

            {activeView === "chat" && (
                <ChatPanel
                    messages={messages}
                    onSend={sendChat}
                    loading={chatLoading}
                    error={chatError}
                    models={models}
                    selectedModel={selectedModel}
                    onModelChange={setSelectedModel}
                    onRefreshModels={loadModels}
                    modelsLoading={modelsLoading}
                    modelsError={modelsError}
                    onNewChat={newChat}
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
                            {loading ? "Scanning..." : "Scan Hardware"}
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
