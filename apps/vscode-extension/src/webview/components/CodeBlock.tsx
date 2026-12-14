
import React, { useEffect, useRef, useState } from "react";

interface CodeBlockProps {
    code: string;
    language?: string;
}

export default function CodeBlock({
    code,
    language = "text"
}: CodeBlockProps) {
    const [copied, setCopied] = useState(false);
    const resetTimer = useRef<ReturnType<typeof setTimeout> | null>(null);

    useEffect(() => {
        return () => {
            if (resetTimer.current) {
                clearTimeout(resetTimer.current);
            }
        };
    }, []);

    const copyCode = async () => {
        try {
            if (navigator.clipboard?.writeText) {
                await navigator.clipboard.writeText(code);
            } else {
                const textarea = document.createElement("textarea");

                textarea.value = code;
                textarea.style.position = "fixed";
                textarea.style.opacity = "0";

                document.body.appendChild(textarea);
                textarea.select();

                const successful = document.execCommand("copy");
                document.body.removeChild(textarea);

                if (!successful) {
                    throw new Error("Clipboard copy failed.");
                }
            }

            setCopied(true);

            if (resetTimer.current) {
                clearTimeout(resetTimer.current);
            }

            resetTimer.current = setTimeout(() => {
                setCopied(false);
            }, 2000);

        } catch (error) {
            console.error("Unable to copy code:", error);
        }
    };

    return (
        <div className="code-block">
            <div className="code-block-header">
                <span className="code-language">
                    {language}
                </span>

                <button
                    className={`code-copy-button ${copied ? "copied" : ""}`}
                    onClick={copyCode}
                    title={copied ? "Copied!" : "Copy code"}
                    aria-label={copied ? "Code copied" : "Copy code"}
                    type="button"
                >
                    {copied ? (
                        <svg
                            viewBox="0 0 24 24"
                            width="16"
                            height="16"
                            fill="none"
                            stroke="currentColor"
                            strokeWidth="2"
                            strokeLinecap="round"
                            strokeLinejoin="round"
                        >
                            <path d="M20 6 9 17l-5-5" />
                        </svg>
                    ) : (
                        <svg
                            viewBox="0 0 24 24"
                            width="16"
                            height="16"
                            fill="none"
                            stroke="currentColor"
                            strokeWidth="2"
                            strokeLinecap="round"
                            strokeLinejoin="round"
                        >
                            <rect x="8" y="8" width="13" height="13" rx="2" />
                            <path d="M16 8V5a2 2 0 0 0-2-2H5a2 2 0 0 0-2 2v9a2 2 0 0 0 2 2h3" />
                        </svg>
                    )}
                </button>
            </div>

            <pre>
                <code className={`language-${language}`}>
                    {code}
                </code>
            </pre>
        </div>
    );
}
