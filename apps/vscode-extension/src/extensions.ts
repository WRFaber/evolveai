
import * as vscode from "vscode";
import { spawn, ChildProcessWithoutNullStreams } from "child_process";
import { createInterface } from "readline";
import * as path from "path";
import * as fs from "fs";

class BackendClient {
    private process?: ChildProcessWithoutNullStreams;
    private nextId = 1;

    private pending = new Map<
        number,
        {
            resolve: (value: unknown) => void;
            reject: (error: Error) => void;
            onChunk?: (content: string) => void;
        }
    >();

    constructor(
        private readonly workspaceRoot: string,
        private readonly databasePath: string,
        private readonly output: vscode.OutputChannel,
        private readonly extensionPath: string,
        private readonly useBundledBackend: boolean
    ) { }

    private start(): void {
        if (this.process && !this.process.killed) {
            return;
        }

        const binaryName =
            process.platform === "win32"
                ? "evolveai-backend.exe"
                : "evolveai-backend";

        const bundled = path.join(this.extensionPath, "bin", binaryName);

        const executable =
            this.useBundledBackend && fs.existsSync(bundled)
                ? bundled
                : path.join(this.workspaceRoot, "target", "debug", binaryName);
        this.output.appendLine(`Starting backend: ${executable}`);

        this.process = spawn(executable, [
            "--database-path",
            this.databasePath
        ], {
            stdio: ["pipe", "pipe", "pipe"],
            env: {
                ...process.env,
                EVOLVEAI_OLLAMA_ENDPOINT:
                    vscode.workspace
                        .getConfiguration("evolveai")
                        .get<string>("ollama.endpoint", ""),
                EVOLVEAI_CONTEXT_TOKENS: String(
                    vscode.workspace
                        .getConfiguration("evolveai")
                        .get<number>("contextTokens", 0),
                ),
                EVOLVEAI_ALLOW_REMOTE_OLLAMA: vscode.workspace
                    .getConfiguration("evolveai")
                    .get<boolean>("ollama.allowRemote", false)
                    ? "1"
                    : "0",
            }
        });

        const current = this.process;

        const reader = createInterface({
            input: current.stdout
        });

        reader.on("line", line => {
            try {
                const response = JSON.parse(line);

                // Handle streaming notifications.
                if (response.method === "chat.chunk") {
                    const id = response.params?.id;
                    const content = response.params?.content;

                    const request = this.pending.get(id);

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
                    request.reject(
                        new Error(response.error.message ?? "Backend error")
                    );
                } else if (
                    response.result &&
                    typeof response.result === "object" &&
                    "error" in response.result
                ) {
                    request.reject(
                        new Error(String(response.result.error))
                    );
                } else {
                    request.resolve(response.result);
                }
            } catch (error) {
                this.output.appendLine(
                    `Backend response error: ${String(error)}`
                );
            }
        });

        current.stderr.on("data", data => {
            this.output.append(data.toString());
        });

        current.on("error", error => {
            this.output.appendLine(
                `Backend startup failed: ${error.message}`
            );
        });

        current.on("close", () => {
            this.process = undefined;

            for (const request of this.pending.values()) {
                request.reject(new Error("Backend process stopped."));
            }

            this.pending.clear();
        });
    }

    async request(
        method: string,
        params?: Record<string, unknown>,
        onChunk?: (content: string) => void
    ): Promise<unknown> {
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

            this.process!.stdin.write(message + "\n", error => {
                if (error) {
                    this.pending.delete(id);
                    reject(error);
                }
            });
        });
    }

    restart(): void {
        this.output.appendLine("Settings changed; restarting backend.");
        this.process?.kill();
    }

    dispose(): void {
        this.process?.kill();
        this.process = undefined;
    }
}

class DashboardProvider implements vscode.WebviewViewProvider {
    constructor(
        private readonly backend: BackendClient,
        private readonly extensionUri: vscode.Uri
    ) { }

    resolveWebviewView(view: vscode.WebviewView): void {
        view.webview.options = {
            enableScripts: true,
            localResourceRoots: [
                vscode.Uri.joinPath(this.extensionUri, "media")
            ]
        };

        const scriptUri = view.webview.asWebviewUri(
            vscode.Uri.joinPath(this.extensionUri, "media", "main.js")
        );

        const styleUri = view.webview.asWebviewUri(
            vscode.Uri.joinPath(this.extensionUri, "media", "main.css")
        );

        view.webview.html = this.getHtml(
            view.webview,
            scriptUri,
            styleUri
        );


        view.webview.onDidReceiveMessage(async message => {
            try {
                if (message.command === "scan") {
                    const result = await this.backend.request(
                        "hardware.scan"
                    );

                    view.webview.postMessage({
                        command: "scanResult",
                        result
                    });

                    return;
                }

                if (message.command === "settings") {
                    view.webview.postMessage({
                        command: "settingsResult",
                        defaultModel: vscode.workspace
                            .getConfiguration("evolveai")
                            .get<string>("defaultModel", "")
                            .trim()
                    });

                    return;
                }

                if (message.command === "models") {
                    const result = await this.backend.request(
                        "models.list"
                    );

                    view.webview.postMessage({
                        command: "modelsResult",
                        result
                    });

                    return;
                }

                if (message.command === "chat") {
                    const result = await this.backend.request(
                        "chat.send",
                        {
                            conversation_id: message.conversationId,
                            model: message.model,
                            message: message.messages
                                .filter((item: any) => item.role === "user")
                                .at(-1)?.content
                        },
                        (content: string) => {
                            view.webview.postMessage({
                                command: "chatChunk",
                                conversationId: message.conversationId,
                                requestId: message.requestId,
                                content
                            });
                        }
                    );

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
                    const result = await this.backend.request(
                        "conversation.list"
                    );

                    view.webview.postMessage({
                        command: "conversationsResult",
                        result
                    });

                    return;
                }

                if (message.command === "loadConversation") {
                    const result = await this.backend.request(
                        "conversation.get",
                        {
                            conversation_id: message.conversationId
                        }
                    );

                    view.webview.postMessage({
                        command: "conversationLoaded",
                        conversationId: message.conversationId,
                        requestId: message.requestId,
                        result
                    });

                    return;
                }

                if (message.command === "createConversation") {
                    const result = await this.backend.request(
                        "conversation.create",
                        {
                            title: message.title
                        }
                    );

                    view.webview.postMessage({
                        command: "conversationCreated",
                        result
                    });

                    return;
                }

                if (message.command === "renameConversation") {
                    const result = await this.backend.request(
                        "conversation.rename",
                        {
                            conversation_id: message.conversationId,
                            title: message.title
                        }
                    );

                    view.webview.postMessage({
                        command: "conversationRenamed",
                        conversationId: message.conversationId,
                        result
                    });

                    return;
                }

                if (message.command === "deleteConversation") {
                    const result = await this.backend.request(
                        "conversation.delete",
                        {
                            conversation_id: message.conversationId
                        }
                    );

                    view.webview.postMessage({
                        command: "conversationDeleted",
                        conversationId: message.conversationId,
                        result
                    });

                    return;
                }

                if (message.command === "searchConversations") {
                    const result = await this.backend.request(
                        "conversation.search",
                        {
                            query: message.query
                        }
                    );

                    view.webview.postMessage({
                        command: "conversationSearchResult",
                        requestId: message.requestId,
                        result
                    });

                    return;
                }

                if (message.command === "loadContextItems") {
                    const result = await this.backend.request(
                        "context.items.list",
                        {
                            conversation_id: message.conversationId
                        }
                    );

                    view.webview.postMessage({
                        command: "contextItemsResult",
                        conversationId: message.conversationId,
                        result
                    });

                    return;
                }

                if (message.command === "updateContextPriority") {
                    const result = await this.backend.request(
                        "context.item.priority",
                        {
                            conversation_id: message.conversationId,
                            item_id: message.itemId,
                            priority: message.priority
                        }
                    );

                    view.webview.postMessage({
                        command: "contextPriorityUpdated",
                        conversationId: message.conversationId,
                        itemId: message.itemId,
                        priority: message.priority,
                        result
                    });

                    return;
                }

                if (message.command === "summarizeConversation") {
                    const result = await this.backend.request(
                        "context.summarize",
                        {
                            conversation_id: message.conversationId,
                            model: message.model
                        }
                    );

                    view.webview.postMessage({
                        command: "summaryResult",
                        conversationId: message.conversationId,
                        result
                    });

                    return;
                }

                if (message.command === "importDocument") {
                    const picked = await vscode.window.showOpenDialog({
                        canSelectMany: true,
                        openLabel: "Add to context",
                        filters: {
                            "Text and code": [
                                "txt", "md", "json", "csv", "log", "yaml", "yml", "toml",
                                "xml", "html", "css", "ts", "tsx", "js", "jsx", "py", "rs",
                                "go", "java", "c", "cpp", "h", "cs", "sql", "sh", "ps1"
                            ]
                        }
                    });

                    const results: { name: string; error?: string }[] = [];

                    for (const uri of picked ?? []) {
                        const name = path.basename(uri.fsPath);

                        try {
                            const bytes = await vscode.workspace.fs.readFile(uri);

                            if (bytes.length > 500_000) {
                                results.push({ name, error: `${name} is larger than 500 KB.` });
                                continue;
                            }

                            const text = Buffer.from(bytes).toString("utf8");

                            if (text.includes("\u0000")) {
                                results.push({ name, error: `${name} looks like a binary file.` });
                                continue;
                            }

                            const result: any = await this.backend.request(
                                "document.import",
                                {
                                    conversation_id: message.conversationId,
                                    name,
                                    content: text
                                }
                            );

                            results.push({ name, error: result?.error });
                        } catch (error) {
                            results.push({ name, error: `${name}: ${String(error)}` });
                        }
                    }

                    view.webview.postMessage({
                        command: "documentsImported",
                        conversationId: message.conversationId,
                        results
                    });

                    return;
                }
            } catch (error) {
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



    private getHtml(
        webview: vscode.Webview,
        scriptUri: vscode.Uri,
        styleUri: vscode.Uri
    ): string {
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



export function activate(context: vscode.ExtensionContext): void {
    const output = vscode.window.createOutputChannel("EvolveAI Backend");

    const workspaceRoot = path.resolve(
        context.extensionPath,
        "../.."
    );

    const storageDirectory = context.globalStorageUri.fsPath;

    fs.mkdirSync(storageDirectory, {
        recursive: true
    });

    const databasePath = path.join(
        storageDirectory,
        "evolveai.db"
    );

    output.appendLine(`Database location: ${databasePath}`);

    const backend = new BackendClient(
        workspaceRoot,
        databasePath,
        output,
        context.extensionPath,
        context.extensionMode !== vscode.ExtensionMode.Development
    );
    const provider = new DashboardProvider(
        backend,
        context.extensionUri
    );

    context.subscriptions.push(
        output,
        { dispose: () => backend.dispose() },
        vscode.window.registerWebviewViewProvider(
            "evolveai.dashboard",
            provider
        ),
        vscode.workspace.onDidChangeConfiguration(event => {
            if (
                event.affectsConfiguration("evolveai.ollama.endpoint") ||
                event.affectsConfiguration("evolveai.contextTokens") ||
                event.affectsConfiguration("evolveai.ollama.allowRemote")
            ) {
                backend.restart();
            }
        }),
    );

    output.appendLine("EvolveAI extension activated.");
}

export function deactivate(): void { }
