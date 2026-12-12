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
class BackendClient {
    workspaceRoot;
    output;
    process;
    nextId = 1;
    pending = new Map();
    constructor(workspaceRoot, output) {
        this.workspaceRoot = workspaceRoot;
        this.output = output;
    }
    start() {
        if (this.process && !this.process.killed) {
            return;
        }
        const executable = path.join(this.workspaceRoot, "target", "debug", process.platform === "win32"
            ? "evolveai-backend.exe"
            : "evolveai-backend");
        this.output.appendLine(`Starting backend: ${executable}`);
        this.process = (0, child_process_1.spawn)(executable, [], {
            stdio: ["pipe", "pipe", "pipe"]
        });
        const current = this.process;
        const reader = (0, readline_1.createInterface)({
            input: current.stdout
        });
        reader.on("line", line => {
            try {
                const response = JSON.parse(line);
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
    async request(method, params) {
        this.start();
        if (!this.process || !this.process.stdin.writable) {
            throw new Error("Backend is not available.");
        }
        const id = this.nextId++;
        return new Promise((resolve, reject) => {
            this.pending.set(id, { resolve, reject });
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
        view.webview.onDidReceiveMessage(async (message) => {
            try {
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
                        model: message.model,
                        messages: message.messages
                    });
                    view.webview.postMessage({
                        command: "chatResult",
                        result
                    });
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
    const backend = new BackendClient(workspaceRoot, output);
    const provider = new DashboardProvider(backend, context.extensionUri);
    context.subscriptions.push(output, { dispose: () => backend.dispose() }, vscode.window.registerWebviewViewProvider("evolveai.dashboard", provider));
    output.appendLine("EvolveAI extension activated.");
}
function deactivate() { }
//# sourceMappingURL=extensions.js.map