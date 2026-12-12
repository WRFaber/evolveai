
import * as vscode from "vscode";
import { spawn, ChildProcessWithoutNullStreams } from "child_process";
import { createInterface } from "readline";
import * as path from "path";

class BackendClient {
    private process?: ChildProcessWithoutNullStreams;
    private nextId = 1;

    private pending = new Map<
        number,
        {
            resolve: (value: unknown) => void;
            reject: (error: Error) => void;
        }
    >();

    constructor(
        private readonly workspaceRoot: string,
        private readonly output: vscode.OutputChannel
    ) { }

    private start(): void {
        if (this.process && !this.process.killed) {
            return;
        }

        const executable = path.join(
            this.workspaceRoot,
            "target",
            "debug",
            process.platform === "win32"
                ? "evolveai-backend.exe"
                : "evolveai-backend"
        );

        this.output.appendLine(`Starting backend: ${executable}`);

        this.process = spawn(executable, [], {
            stdio: ["pipe", "pipe", "pipe"]
        });

        const current = this.process;

        const reader = createInterface({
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
        params?: Record<string, unknown>
    ): Promise<unknown> {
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

            this.process!.stdin.write(message + "\n", error => {
                if (error) {
                    this.pending.delete(id);
                    reject(error);
                }
            });
        });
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
                            model: message.model,
                            messages: message.messages
                        }
                    );

                    view.webview.postMessage({
                        command: "chatResult",
                        result
                    });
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

    const backend = new BackendClient(workspaceRoot, output);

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
        )
    );

    output.appendLine("EvolveAI extension activated.");
}

export function deactivate(): void { }
