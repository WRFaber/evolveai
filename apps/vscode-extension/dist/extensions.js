"use strict";
var __createBinding = (this && this.__createBinding) || (Object.create ? (function(o, m, k, k2) {
    if (k2 === undefined) k2 = k;
    var desc = Object.getOwnPropertyDescriptor(m, k);
    if (!desc || ("get" in desc ? !m.__esModule : desc.writable || desc.configurable)) {
      desc = { enumerable: true, get: function() { return m[k]; } };
    }
    Object.defineProperty(o, k2, desc);
}) : (function(o, m, k, k2) {
    if (k2 === undefined) k2 = k;
    o[k2] = m[k];
}));
var __setModuleDefault = (this && this.__setModuleDefault) || (Object.create ? (function(o, v) {
    Object.defineProperty(o, "default", { enumerable: true, value: v });
}) : function(o, v) {
    o["default"] = v;
});
var __importStar = (this && this.__importStar) || (function () {
    var ownKeys = function(o) {
        ownKeys = Object.getOwnPropertyNames || function (o) {
            var ar = [];
            for (var k in o) if (Object.prototype.hasOwnProperty.call(o, k)) ar[ar.length] = k;
            return ar;
        };
        return ownKeys(o);
    };
    return function (mod) {
        if (mod && mod.__esModule) return mod;
        var result = {};
        if (mod != null) for (var k = ownKeys(mod), i = 0; i < k.length; i++) if (k[i] !== "default") __createBinding(result, mod, k[i]);
        __setModuleDefault(result, mod);
        return result;
    };
})();
Object.defineProperty(exports, "__esModule", { value: true });
exports.activate = activate;
exports.deactivate = deactivate;
const vscode = __importStar(require("vscode"));
const child_process_1 = require("child_process");
const readline_1 = require("readline");
const path = __importStar(require("path"));
const fs = __importStar(require("fs"));
class BackendClient {
    workspaceRoot;
    databasePath;
    output;
    process;
    nextId = 1;
    pending = new Map();
    constructor(workspaceRoot, databasePath, output) {
        this.workspaceRoot = workspaceRoot;
        this.databasePath = databasePath;
        this.output = output;
    }
    log(message) {
        this.output.appendLine(message);
    }
    start() {
        if (this.process && !this.process.killed) {
            return;
        }
        const executable = path.join(this.workspaceRoot, "target", "debug", process.platform === "win32"
            ? "evolveai-backend.exe"
            : "evolveai-backend");
        this.output.appendLine(`Starting backend: ${executable}`);
        this.process = (0, child_process_1.spawn)(executable, [
            "--database-path",
            this.databasePath
        ], {
            stdio: ["pipe", "pipe", "pipe"]
        });
        const current = this.process;
        const reader = (0, readline_1.createInterface)({
            input: current.stdout
        });
        reader.on("line", line => {
            try {
                const response = JSON.parse(line);
                // Handle streaming notifications.
                if (response.method === "chat.chunk") {
                    this.output.appendLine(`STREAM RECEIVED: ${JSON.stringify(response)}`);
                    const id = response.params?.id;
                    const content = response.params?.content;
                    const request = this.pending.get(id);
                    this.output.appendLine(`STREAM REQUEST ID: ${id}, FOUND: ${!!request}`);
                    if (request && typeof content === "string") {
                        request.onChunk?.(content);
                    }
                    return;
                }
                const id = response.id;
                const request = this.pending.get(id);
                if (!request) {
                    return;
                }
                this.pending.delete(id);
                if (response.error) {
                    request.reject(new Error(response.error.message ?? "Backend error"));
                }
                else if (response.result &&
                    typeof response.result === "object" &&
                    "error" in response.result) {
                    request.reject(new Error(String(response.result.error)));
                }
                else {
                    request.resolve(response.result);
                }
            }
            catch (error) {
                this.output.appendLine(`Backend response error: ${String(error)}`);
            }
        });
        current.stderr.on("data", data => {
            this.output.append(data.toString());
        });
        current.on("error", error => {
            this.output.appendLine(`Backend startup failed: ${error.message}`);
        });
        current.on("close", () => {
            this.process = undefined;
            for (const request of this.pending.values()) {
                request.reject(new Error("Backend process stopped."));
            }
            this.pending.clear();
        });
    }
    async request(method, params, onChunk) {
        this.start();
        if (!this.process || !this.process.stdin.writable) {
            throw new Error("Backend is not available.");
        }
        const id = this.nextId++;
        return new Promise((resolve, reject) => {
            this.pending.set(id, {
                resolve,
                reject,
                onChunk
            });
            const message = JSON.stringify({
                jsonrpc: "2.0",
                id,
                method,
                ...(params ? { params } : {})
            });
            this.process.stdin.write(message + "\n", error => {
                if (error) {
                    this.pending.delete(id);
                    reject(error);
                }
            });
        });
    }
    dispose() {
        this.process?.kill();
        this.process = undefined;
    }
}
class DashboardProvider {
    backend;
    extensionUri;
    constructor(backend, extensionUri) {
        this.backend = backend;
        this.extensionUri = extensionUri;
    }
    resolveWebviewView(view) {
        view.webview.options = {
            enableScripts: true,
            localResourceRoots: [
                vscode.Uri.joinPath(this.extensionUri, "media")
            ]
        };
        const scriptUri = view.webview.asWebviewUri(vscode.Uri.joinPath(this.extensionUri, "media", "main.js"));
        const styleUri = view.webview.asWebviewUri(vscode.Uri.joinPath(this.extensionUri, "media", "main.css"));
        view.webview.html = this.getHtml(view.webview, scriptUri, styleUri);
        view.webview.postMessage({
            command: "streamTest",
            content: "Testing webview communication"
        });
        view.webview.onDidReceiveMessage(async (message) => {
            try {
                if (message.command === "webviewReady") {
                    this.backend.log("WEBVIEW READY: React listener registered");
                    const delivered = await view.webview.postMessage({
                        command: "streamTest",
                        content: "Webview communication confirmed"
                    });
                    this.backend.log(`STREAM TEST DELIVERY RESULT: ${delivered}`);
                    return;
                }
                if (message.command === "scan") {
                    const result = await this.backend.request("hardware.scan");
                    view.webview.postMessage({
                        command: "scanResult",
                        result
                    });
                    return;
                }
                if (message.command === "models") {
                    const result = await this.backend.request("models.list");
                    view.webview.postMessage({
                        command: "modelsResult",
                        result
                    });
                    return;
                }
                if (message.command === "chat") {
                    const result = await this.backend.request("chat.send", {
                        conversation_id: message.conversationId,
                        model: message.model,
                        messages: message.messages,
                        priorities: message.priorities
                    }, (content) => {
                        this.backend.log(`FORWARDING CHUNK TO WEBVIEW: ${JSON.stringify(content)}`);
                        view.webview.postMessage({
                            command: "chatChunk",
                            conversationId: message.conversationId,
                            content
                        });
                    });
                    view.webview.postMessage({
                        command: "chatResult",
                        conversationId: message.conversationId,
                        requestId: message.requestId,
                        result
                    });
                    return;
                }
                if (message.command === "copyText") {
                    if (typeof message.text === "string") {
                        await vscode.env.clipboard.writeText(message.text);
                    }
                    return;
                }
                if (message.command === "conversations") {
                    const result = await this.backend.request("conversation.list");
                    view.webview.postMessage({
                        command: "conversationsResult",
                        result
                    });
                    return;
                }
                if (message.command === "loadConversation") {
                    const result = await this.backend.request("conversation.get", {
                        conversation_id: message.conversationId
                    });
                    view.webview.postMessage({
                        command: "conversationLoaded",
                        conversationId: message.conversationId,
                        requestId: message.requestId,
                        result
                    });
                    return;
                }
                if (message.command === "createConversation") {
                    const result = await this.backend.request("conversation.create", {
                        title: message.title
                    });
                    view.webview.postMessage({
                        command: "conversationCreated",
                        result
                    });
                    return;
                }
                if (message.command === "renameConversation") {
                    const result = await this.backend.request("conversation.rename", {
                        conversation_id: message.conversationId,
                        title: message.title
                    });
                    view.webview.postMessage({
                        command: "conversationRenamed",
                        conversationId: message.conversationId,
                        result
                    });
                    return;
                }
                if (message.command === "deleteConversation") {
                    const result = await this.backend.request("conversation.delete", {
                        conversation_id: message.conversationId
                    });
                    view.webview.postMessage({
                        command: "conversationDeleted",
                        conversationId: message.conversationId,
                        result
                    });
                    return;
                }
                if (message.command === "searchConversations") {
                    const result = await this.backend.request("conversation.search", {
                        query: message.query
                    });
                    view.webview.postMessage({
                        command: "conversationSearchResult",
                        requestId: message.requestId,
                        result
                    });
                    return;
                }
            }
            catch (error) {
                view.webview.postMessage({
                    command: "error",
                    operation: message.command,
                    message: error instanceof Error
                        ? error.message
                        : String(error)
                });
            }
        });
    }
    getHtml(webview, scriptUri, styleUri) {
        return `
    <!DOCTYPE html>
    <html lang="en">
    <head>
        <meta charset="UTF-8">

        <meta
            name="viewport"
            content="width=device-width, initial-scale=1.0"
        >

        <meta
            http-equiv="Content-Security-Policy"
            content="
                default-src 'none';
                script-src 'nonce-evolveai';
                style-src ${webview.cspSource} 'unsafe-inline';
            "
        >

        <link
            rel="stylesheet"
            href="${styleUri}"
        >

        <title>EvolveAI</title>
    </head>

    <body>
        <div id="root"></div>

        <script
            nonce="evolveai"
            src="${scriptUri}"
        ></script>
    </body>
    </html>
`;
    }
}
function activate(context) {
    const output = vscode.window.createOutputChannel("EvolveAI Backend");
    const workspaceRoot = path.resolve(context.extensionPath, "../..");
    const storageDirectory = context.globalStorageUri.fsPath;
    fs.mkdirSync(storageDirectory, {
        recursive: true
    });
    const databasePath = path.join(storageDirectory, "evolveai.db");
    output.appendLine(`Database location: ${databasePath}`);
    const backend = new BackendClient(workspaceRoot, databasePath, output);
    const provider = new DashboardProvider(backend, context.extensionUri);
    context.subscriptions.push(output, { dispose: () => backend.dispose() }, vscode.window.registerWebviewViewProvider("evolveai.dashboard", provider));
    output.appendLine("EvolveAI extension activated.");
}
function deactivate() { }
//# sourceMappingURL=extensions.js.map