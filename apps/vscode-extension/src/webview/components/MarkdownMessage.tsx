
import React from "react";
import ReactMarkdown from "react-markdown";
import remarkGfm from "remark-gfm";
import rehypeHighlight from "rehype-highlight";
import CodeBlock from "./CodeBlock";

import "highlight.js/styles/github-dark.css";

interface Props {
    content: string;
}

function extractText(node: React.ReactNode): string {
    if (typeof node === "string" || typeof node === "number") {
        return String(node);
    }

    if (Array.isArray(node)) {
        return node.map(extractText).join("");
    }

    if (React.isValidElement(node)) {
        return extractText(
            (node.props as { children?: React.ReactNode }).children
        );
    }

    return "";
}

export default function MarkdownMessage({ content }: Props) {
    return (
        <div className="markdown-message">
            <ReactMarkdown
                remarkPlugins={[remarkGfm]}
                rehypePlugins={[rehypeHighlight]}
                components={{
                    pre({ children }) {
                        const child = React.Children.toArray(children)[0];

                        if (React.isValidElement(child)) {
                            const props = child.props as {
                                className?: string;
                                children?: React.ReactNode;
                            };

                            const match = /language-(\w+)/.exec(
                                props.className || ""
                            );

                            return (
                                <CodeBlock
                                    language={match?.[1] || "text"}
                                    code={extractText(props.children).replace(/\n$/, "")}
                                />
                            );
                        }

                        return <pre>{children}</pre>;
                    },

                    code({ children, className, ...props }) {
                        return (
                            <code className="inline-code" {...props}>
                                {children}
                            </code>
                        );
                    }
                }}
            >
                {content}
            </ReactMarkdown>
        </div>
    );
}
