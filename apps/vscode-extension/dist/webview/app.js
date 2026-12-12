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
    const [chatError, setChatError] = (0, react_1.useState)(null);
    const [models, setModels] = (0, react_1.useState)([]);
    const [selectedModel, setSelectedModel] = (0, react_1.useState)("");
    const [modelsLoading, setModelsLoading] = (0, react_1.useState)(false);
    const [modelsError, setModelsError] = (0, react_1.useState)(null);
    const loadModels = () => {
        setModelsLoading(true);
        setModelsError(null);
        vscode.postMessage({ command: "models" });
    };
    (0, react_1.useEffect)(() => {
        const handleMessage = (event) => {
            const message = event.data;
            if (message.command === "scanResult") {
                setHardware(message.result);
                setStatus("Hardware scan completed");
                setLoading(false);
            }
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
            }
            if (message.command === "chatResult") {
                const content = message.result?.content;
                if (typeof content !== "string") {
                    setChatError("Invalid chat response.");
                }
                else {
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
                }
                else if (message.operation === "models") {
                    setModelsError(message.message);
                    setModelsLoading(false);
                }
                else {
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
    const sendChat = (model, updatedMessages) => {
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
        if (chatLoading)
            return;
        setMessages([]);
        setChatError(null);
    };
    return ((0, jsx_runtime_1.jsxs)("main", { children: [(0, jsx_runtime_1.jsxs)("nav", { className: "evolve-navigation", children: [(0, jsx_runtime_1.jsx)("button", { className: activeView === "chat" ? "active" : "", onClick: () => setActiveView("chat"), children: "AI Chat" }), (0, jsx_runtime_1.jsx)("button", { className: activeView === "hardware" ? "active" : "", onClick: () => setActiveView("hardware"), children: "Hardware" })] }), activeView === "chat" && ((0, jsx_runtime_1.jsx)(ChatPanel_1.default, { messages: messages, onSend: sendChat, loading: chatLoading, error: chatError, models: models, selectedModel: selectedModel, onModelChange: setSelectedModel, onRefreshModels: loadModels, modelsLoading: modelsLoading, modelsError: modelsError, onNewChat: newChat })), activeView === "hardware" && (hardware ? ((0, jsx_runtime_1.jsx)(HardwareDashboard_1.default, { hardware: hardware, onRefresh: scanHardware, loading: loading })) : ((0, jsx_runtime_1.jsxs)("div", { style: { padding: 16 }, children: [(0, jsx_runtime_1.jsx)("h1", { children: "EvolveAI Hardware" }), (0, jsx_runtime_1.jsx)("p", { children: status }), (0, jsx_runtime_1.jsx)("button", { onClick: scanHardware, disabled: loading, children: loading ? "Scanning..." : "Scan Hardware" })] }))), activeView === "hardware" && hardware && ((0, jsx_runtime_1.jsx)("p", { style: { padding: "0 12px" }, children: status }))] }));
}
//# sourceMappingURL=App.js.map