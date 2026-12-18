use evolveai_agent::Agent;
use evolveai_capabilities::{CapabilityDispatcher, CapabilityRegistry, register_all_capabilities};
use evolveai_context_manager::{
    ContextConfig, ContextManager, MessagePriority, PrioritizedMessage,
};
use evolveai_database::{ContextPriority, Database, serialize_context};
use evolveai_llm::{LlmClient, LlmMessage, OllamaLlmClient};
use serde_json::{Value, json};
use std::collections::HashMap;
use tokio::io::{self, AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::mpsc;

const DEFAULT_OLLAMA_ENDPOINT: &str = "http://127.0.0.1:11434";
fn ollama_endpoint() -> String {
    std::env::var("EVOLVEAI_OLLAMA_ENDPOINT")
        .ok()
        .map(|value| value.trim().trim_end_matches('/').to_string())
        .filter(|value| !value.is_empty())
        .unwrap_or_else(|| DEFAULT_OLLAMA_ENDPOINT.to_string())
}

/// The user's setting. 0 means automatic.
fn configured_context_tokens() -> usize {
    match std::env::var("EVOLVEAI_CONTEXT_TOKENS")
        .ok()
        .and_then(|value| value.trim().parse::<usize>().ok())
    {
        None | Some(0) => 0,
        Some(value) => value.clamp(2_048, 1_048_576),
    }
}

static GPU_MEMORY: std::sync::OnceLock<Option<u64>> = std::sync::OnceLock::new();

/// Total dedicated memory across discrete GPUs, detected once.
async fn discrete_vram_bytes() -> Option<u64> {
    if let Some(cached) = GPU_MEMORY.get() {
        return *cached;
    }

    let profile = evolveai_hardware::HardwareProfile::detect_all().await;

    let total: u64 = profile
        .gpus
        .iter()
        .filter(|gpu| matches!(gpu.device_type, evolveai_hardware::GpuDeviceType::Discrete))
        .filter_map(|gpu| gpu.dedicated_vram_bytes)
        .sum();

    let value = if total > 0 { Some(total) } else { None };
    let _ = GPU_MEMORY.set(value);
    value
}

async fn effective_context_tokens(model: &str) -> usize {
    let setting = configured_context_tokens();
    let endpoint = ollama_endpoint();

    let info = evolveai_model_manager::get_model_context_info(&endpoint, model)
        .await
        .unwrap_or_default();

    let effective = if setting > 0 {
        match info.max_context {
            Some(model_max) => setting.min(model_max as usize).max(2_048),
            None => setting,
        }
    } else {
        let size = evolveai_model_manager::list_ollama_models(&endpoint)
            .await
            .ok()
            .and_then(|models| {
                models
                    .into_iter()
                    .find(|entry| entry.name == model)
                    .map(|entry| entry.size_bytes)
            });

        let vram = discrete_vram_bytes().await;

        eprintln!(
            "[context] auto: vram={vram:?} model_size={size:?} kv_bytes_per_token={:?} kv_fixed_bytes={}",
            info.kv_bytes_per_token, info.kv_fixed_bytes
        );

        evolveai_model_manager::auto_context_tokens(vram, size, &info)
    };

    eprintln!(
        "[context] window={effective} (setting={setting}, model max={:?})",
        info.max_context
    );

    effective
}

fn configured_context_manager(max_tokens: usize) -> ContextManager {
    ContextManager::new(ContextConfig {
        max_tokens,
        reserved_output_tokens: (max_tokens / 4).min(2_048),
        min_recent_messages: 4,
    })
}

fn parameter_id(params: &Value) -> Result<i64, String> {
    params
        .get("conversation_id")
        .and_then(Value::as_i64)
        .filter(|id| *id > 0)
        .ok_or_else(|| "A valid conversation_id is required.".to_string())
}

fn database_error(error: impl std::fmt::Display) -> Value {
    json!({
        "error": error.to_string()
    })
}

fn to_message_priority(priority: &ContextPriority) -> MessagePriority {
    match priority {
        ContextPriority::High => MessagePriority::High,
        ContextPriority::Medium => MessagePriority::Medium,
        ContextPriority::Low => MessagePriority::Low,
        ContextPriority::Exclude => MessagePriority::Exclude,
    }
}

// --------------------------------------------------
// Chat and persistence
// --------------------------------------------------

async fn handle_chat<F>(params: &Value, database: &Database, mut on_chunk: F) -> Value
where
    F: FnMut(String) + Send,
{
    let model = match params.get("model").and_then(Value::as_str) {
        Some(model) if !model.trim().is_empty() => model.to_string(),
        _ => {
            return json!({
                "error": "A valid Ollama model name is required."
            });
        }
    };

    let ctx_tokens = effective_context_tokens(&model).await;

    let user_content = match params.get("message").and_then(Value::as_str) {
        Some(message) if !message.trim().is_empty() => message.trim().to_string(),
        _ => {
            return json!({
                "error": "A valid user message is required."
            });
        }
    };

    // Resolve the persistent conversation.
    let conversation_id = match params.get("conversation_id") {
        Some(value) => match value.as_i64() {
            Some(id) if id > 0 => match database.get_conversation(id) {
                Ok(Some(_)) => id,
                Ok(None) => {
                    return json!({
                        "error": "Conversation not found."
                    });
                }
                Err(error) => return database_error(error),
            },
            _ => {
                return json!({
                    "error": "Invalid conversation_id."
                });
            }
        },
        None => match database.create_conversation(None) {
            Ok(conversation) => conversation.id,
            Err(error) => return database_error(error),
        },
    };

    // Reconstruct from the active context snapshot when available.    // SQLite is authoritative: load the full conversation history.
    let stored_messages = match database.list_messages(conversation_id) {
        Ok(messages) => messages,
        Err(error) => return database_error(error),
    };

    // Per-message priorities. Messages without a row default to medium.
    let priorities: HashMap<i64, MessagePriority> =
        match database.list_context_items(conversation_id) {
            Ok(items) => items
                .into_iter()
                .map(|item| (item.message_id, to_message_priority(&item.priority)))
                .collect(),
            Err(error) => return database_error(error),
        };

    let mut prioritized: Vec<PrioritizedMessage> = stored_messages
        .into_iter()
        .map(|message| {
            let priority = priorities
                .get(&message.id)
                .copied()
                .unwrap_or(MessagePriority::Medium);

            let tool_calls = message
                .tool_calls_json
                .as_deref()
                .and_then(|value| serde_json::from_str(value).ok())
                .unwrap_or_default();

            PrioritizedMessage {
                message: LlmMessage {
                    role: message.role,
                    content: message.content,
                    tool_calls,
                    tool_name: message.tool_name,
                },
                priority,
            }
        })
        .collect();

    // Persist the new user message.
    if let Err(error) = database.save_message(conversation_id, "user", &user_content) {
        return database_error(error);
    }

    prioritized.push(PrioritizedMessage {
        message: LlmMessage {
            role: "user".to_string(),
            content: user_content,
            tool_calls: Vec::new(),
            tool_name: None,
        },
        priority: MessagePriority::Medium,
    });

    // Select what the model sees, honoring priorities and the token budget.
    let selected = match configured_context_manager(ctx_tokens)
        .prepare_context_with_priorities(&prioritized)
    {
        Ok(context) => context,
        Err(error) => {
            return json!({
                "error": format!("Could not prepare context: {error}"),
                "conversation_id": conversation_id
            });
        }
    };

    eprintln!(
        "[context] sent={} removed={} tokens={}/{}",
        selected.messages.len(),
        selected.removed_messages,
        selected.estimated_tokens,
        selected.available_tokens
    );

    let context_stats = json!({
        "estimated_tokens": selected.estimated_tokens,
        "available_tokens": selected.available_tokens,
        "max_tokens": selected.max_tokens,
        "reserved_output_tokens": selected.reserved_output_tokens,
        "utilization_percent": selected.utilization_percent,
        "removed_messages": selected.removed_messages,
        "truncated": selected.context_is_truncated
    });

    let mut messages = selected.messages;

    // Initialize Ollama.
    let llm = match OllamaLlmClient::new(&ollama_endpoint())
        .map(|client| client.with_num_ctx(ctx_tokens as u32))
    {
        Ok(client) => Box::new(client),
        Err(error) => {
            return json!({
                "error": format!("Could not initialize Ollama: {error}"),
                "conversation_id": conversation_id
            });
        }
    };

    let mut registry = CapabilityRegistry::new();
    register_all_capabilities(&mut registry);

    let dispatcher = CapabilityDispatcher::new(registry);
    let agent = Agent::new(llm, dispatcher, model);

    match agent
        .chat_stream_with_observer(&mut messages, &mut on_chunk, |message| {
            let tool_calls_json = if message.tool_calls.is_empty() {
                None
            } else {
                Some(
                    serde_json::to_string(&message.tool_calls)
                        .map_err(|error| error.to_string())?,
                )
            };

            database
                .save_message_with_metadata(
                    conversation_id,
                    &message.role,
                    &message.content,
                    tool_calls_json.as_deref(),
                    message.tool_name.as_deref(),
                )
                .map_err(|error| error.to_string())?;

            Ok(())
        })
        .await
    {
        Ok(content) => {
            // Prepare the next context snapshot.
            let context_manager = configured_context_manager(ctx_tokens);

            let context = match context_manager.prepare_context(&messages) {
                Ok(context) => context,
                Err(error) => {
                    return json!({
                        "error": format!(
                            "Response generated, but context preparation failed: {error}"
                        ),
                        "content": content,
                        "conversation_id": conversation_id
                    });
                }
            };

            // Serialize the prepared context.
            let serialized = match serialize_context(&context.messages) {
                Ok(serialized) => serialized,
                Err(error) => {
                    return json!({
                        "error": format!(
                            "Response generated, but context serialization failed: {error}"
                        ),
                        "content": content,
                        "conversation_id": conversation_id
                    });
                }
            };

            // Save as a new immutable context version.
            if let Err(error) =
                database.save_context(conversation_id, &serialized, context.estimated_tokens)
            {
                return json!({
                    "error": format!(
                        "Response generated, but context persistence failed: {error}"
                    ),
                    "content": content,
                    "conversation_id": conversation_id
                });
            }

            json!({
                "content": content,
                "conversation_id": conversation_id,
                "context": context_stats
            })
        }
        Err(error) => json!({
            "error": error,
            "conversation_id": conversation_id
        }),
    }
}

fn handle_priority_request(method: &str, params: &Value, database: &Database) -> Value {
    let conversation_id = match parameter_id(params) {
        Ok(id) => id,
        Err(error) => return json!({ "error": error }),
    };

    match method {
        "conversation.priorities" => match database.list_context_items(conversation_id) {
            Ok(items) => json!({
                "items": items
            }),
            Err(error) => database_error(error),
        },

        "message.priority.update" => {
            let item_id = match params.get("item_id").and_then(Value::as_i64) {
                Some(id) if id > 0 => id,
                _ => {
                    return json!({
                        "error": "A valid context item ID is required."
                    });
                }
            };

            let priority = match params.get("priority").and_then(Value::as_str) {
                Some(value) => match ContextPriority::try_from(value) {
                    Ok(priority) => priority,
                    Err(_) => {
                        return json!({
                            "error": "Invalid priority. Use high, medium, low, or exclude."
                        });
                    }
                },
                None => {
                    return json!({
                        "error": "A priority is required."
                    });
                }
            };

            match database.update_context_item_priority(conversation_id, item_id, priority) {
                Ok(true) => json!({
                    "success": true
                }),
                Ok(false) => json!({
                    "error": "Context item not found."
                }),
                Err(error) => database_error(error),
            }
        }

        _ => json!({
            "error": "Unknown priority operation."
        }),
    }
}

fn handle_context_request(method: &str, params: &Value, database: &Database) -> Value {
    match method {
        "context.items.list" => {
            let conversation_id = match parameter_id(params) {
                Ok(id) => id,
                Err(error) => return json!({ "error": error }),
            };

            match database.list_context_items(conversation_id) {
                Ok(items) => json!({
                    "items": items
                }),
                Err(error) => database_error(error),
            }
        }

        "context.item.priority" => {
            let conversation_id = match parameter_id(params) {
                Ok(id) => id,
                Err(error) => return json!({ "error": error }),
            };

            let item_id = match params.get("item_id").and_then(Value::as_i64) {
                Some(id) if id > 0 => id,
                _ => {
                    return json!({
                        "error": "A valid item_id is required."
                    });
                }
            };

            let priority = match params.get("priority").and_then(Value::as_str) {
                Some(value) => match evolveai_database::ContextPriority::try_from(value) {
                    Ok(priority) => priority,
                    Err(error) => return json!({ "error": error }),
                },
                None => {
                    return json!({
                        "error": "A valid priority is required."
                    });
                }
            };

            match database.update_context_item_priority(conversation_id, item_id, priority) {
                Ok(true) => json!({ "success": true }),
                Ok(false) => json!({
                    "error": "Context item not found."
                }),
                Err(error) => database_error(error),
            }
        }

        _ => json!({
            "error": "Unknown context method."
        }),
    }
}

async fn handle_summarize(params: &Value, database: &Database) -> Value {
    let conversation_id = match parameter_id(params) {
        Ok(id) => id,
        Err(error) => return json!({ "error": error }),
    };

    let model = match params.get("model").and_then(Value::as_str) {
        Some(model) if !model.trim().is_empty() => model.to_string(),
        _ => return json!({ "error": "A model is required." }),
    };

    let ctx_tokens = effective_context_tokens(&model).await;

    let conversation = match database.get_conversation(conversation_id) {
        Ok(Some(conversation)) => conversation,
        Ok(None) => return json!({ "error": "Conversation not found." }),
        Err(error) => return database_error(error),
    };

    let items = match database.list_context_items(conversation_id) {
        Ok(items) => items,
        Err(error) => return database_error(error),
    };

    // Build a labeled transcript: skip excluded items and raw tool output.
    let mut entries: Vec<(ContextPriority, String)> = Vec::new();

    for item in items {
        if item.priority == ContextPriority::Exclude
            || (item.role != "user" && item.role != "assistant")
            || item.content.trim().is_empty()
        {
            continue;
        }

        let limit = if item.content.starts_with("[[document:") {
            12_000
        } else {
            3_000
        };
        let text: String = item.content.chars().take(limit).collect();

        let line = format!(
            "[{}] {}: {}",
            item.priority.as_str().to_uppercase(),
            item.role.to_uppercase(),
            text
        );

        entries.push((item.priority, line));
    }

    if entries.is_empty() {
        return json!({ "error": "There is nothing to summarize." });
    }

    // Keep the transcript bounded: drop Low, then Medium (oldest first).
    let max_chars: usize = ctx_tokens * 2;
    let mut included = vec![true; entries.len()];
    let mut total: usize = entries.iter().map(|(_, line)| line.len()).sum();

    for drop in [ContextPriority::Low, ContextPriority::Medium] {
        for index in 0..entries.len() {
            if total <= max_chars {
                break;
            }

            if included[index] && entries[index].0 == drop {
                included[index] = false;
                total -= entries[index].1.len();
            }
        }
    }

    let transcript = entries
        .iter()
        .zip(included.iter())
        .filter(|(_, keep)| **keep)
        .map(|((_, line), _)| line.as_str())
        .collect::<Vec<_>>()
        .join("\n\n");

    let system_prompt = "You condense a developer's pair-programming conversation into a brief \
        that lets a fresh conversation continue the work. Each line is tagged with a priority. \
        Preserve HIGH items in detail, compress MEDIUM items, and mention LOW items only if \
        essential. Capture: the overall goal, decisions made and why, constraints, current \
        status, open tasks and next steps, and important file names, APIs or code details. \
        Write concise Markdown with those sections. Do not invent anything.";

    let llm = match OllamaLlmClient::new(&ollama_endpoint())
        .map(|client| client.with_num_ctx(ctx_tokens as u32))
    {
        Ok(client) => client,
        Err(error) => {
            return json!({ "error": format!("Could not initialize Ollama: {error}") });
        }
    };

    let messages = vec![
        LlmMessage {
            role: "system".to_string(),
            content: system_prompt.to_string(),
            tool_calls: Vec::new(),
            tool_name: None,
        },
        LlmMessage {
            role: "user".to_string(),
            content: format!("Conversation to condense:\n\n{transcript}"),
            tool_calls: Vec::new(),
            tool_name: None,
        },
    ];

    let summary = match llm.chat(&model, messages, Vec::new()).await {
        Ok(response) if !response.content.trim().is_empty() => response.content.trim().to_string(),
        Ok(_) => return json!({ "error": "The model returned an empty summary." }),
        Err(error) => return json!({ "error": format!("Summary generation failed: {error}") }),
    };

    // New conversation seeded with the summary as a system message.
    let title = format!("{} (summary)", conversation.title);

    let new_conversation = match database.create_conversation(Some(&title)) {
        Ok(conversation) => conversation,
        Err(error) => return database_error(error),
    };

    let seeded = format!(
        "Summary of the previous conversation \"{}\":\n\n{}",
        conversation.title, summary
    );

    if let Err(error) = database.save_message(new_conversation.id, "system", &seeded) {
        return database_error(error);
    }

    json!({
        "conversation": new_conversation,
        "summary": summary
    })
}

fn handle_document_import(params: &Value, database: &Database) -> Value {
    let ctx_tokens = match configured_context_tokens() {
        0 => 16_384,
        value => value,
    };

    let conversation_id = match parameter_id(params) {
        Ok(id) => id,
        Err(error) => return json!({ "error": error }),
    };

    let name = match params.get("name").and_then(Value::as_str) {
        Some(name) if !name.trim().is_empty() => name.trim().to_string(),
        _ => return json!({ "error": "A document name is required." }),
    };

    let content = match params.get("content").and_then(Value::as_str) {
        Some(content) if !content.trim().is_empty() => content.to_string(),
        _ => return json!({ "error": format!("{name} is empty.") }),
    };

    match database.get_conversation(conversation_id) {
        Ok(Some(_)) => {}
        Ok(None) => return json!({ "error": "Conversation not found." }),
        Err(error) => return database_error(error),
    }

    // Reject documents that would crowd out the rest of the conversation.
    let manager = configured_context_manager(ctx_tokens);
    let tokens = ContextManager::estimate_tokens(&content);
    let limit = manager.available_tokens() * 3 / 4;

    if tokens > limit {
        return json!({
            "error": format!(
                "{name} is about {tokens} tokens; the limit is {limit} at the current context size."
            )
        });
    }

    let body = format!("[[document: {name}]]\n{content}");

    match database.save_message(conversation_id, "user", &body) {
        Ok(message) => json!({
            "success": true,
            "message_id": message.id,
            "estimated_tokens": tokens
        }),
        Err(error) => database_error(error),
    }
}

// --------------------------------------------------
// Model inventory
// --------------------------------------------------

async fn handle_models_list() -> Value {
    match evolveai_model_manager::list_ollama_models(&ollama_endpoint()).await {
        Ok(models) => serde_json::to_value(models).unwrap_or_else(|error| {
            json!({
                "error": format!("Model serialization failed: {error}")
            })
        }),
        Err(error) => json!({
            "error": error
        }),
    }
}

// --------------------------------------------------
// Conversation operations
// --------------------------------------------------

fn handle_conversation_request(method: &str, params: &Value, database: &Database) -> Value {
    match method {
        "conversation.create" => {
            let title = params.get("title").and_then(Value::as_str);

            match database.create_conversation(title) {
                Ok(conversation) => json!({
                    "conversation": conversation
                }),
                Err(error) => database_error(error),
            }
        }

        "conversation.list" => match database.list_conversations() {
            Ok(conversations) => json!({
                "conversations": conversations
            }),
            Err(error) => database_error(error),
        },

        "conversation.get" => {
            let id = match parameter_id(params) {
                Ok(id) => id,
                Err(error) => return json!({ "error": error }),
            };

            match database.get_conversation(id) {
                Ok(Some(conversation)) => match database.list_messages(id) {
                    Ok(messages) => json!({
                        "conversation": conversation,
                        "messages": messages
                    }),
                    Err(error) => database_error(error),
                },
                Ok(None) => json!({
                    "error": "Conversation not found."
                }),
                Err(error) => database_error(error),
            }
        }

        "conversation.rename" => {
            let id = match parameter_id(params) {
                Ok(id) => id,
                Err(error) => return json!({ "error": error }),
            };

            let title = match params.get("title").and_then(Value::as_str) {
                Some(title) if !title.trim().is_empty() => title,
                _ => {
                    return json!({
                        "error": "A valid conversation title is required."
                    });
                }
            };

            match database.rename_conversation(id, title) {
                Ok(true) => match database.get_conversation(id) {
                    Ok(Some(conversation)) => json!({
                        "success": true,
                        "conversation": conversation
                    }),
                    Ok(None) => json!({
                        "error": "Conversation not found after rename."
                    }),
                    Err(error) => database_error(error),
                },

                Ok(false) => json!({
                    "error": "Conversation not found or title unchanged."
                }),

                Err(error) => database_error(error),
            }
        }

        "conversation.delete" => {
            let id = match parameter_id(params) {
                Ok(id) => id,
                Err(error) => return json!({ "error": error }),
            };

            match database.delete_conversation(id) {
                Ok(true) => json!({
                    "success": true
                }),
                Ok(false) => json!({
                    "error": "Conversation not found."
                }),
                Err(error) => database_error(error),
            }
        }

        "conversation.search" => {
            let query = params.get("query").and_then(Value::as_str).unwrap_or("");

            match database.search_conversations(query) {
                Ok(conversations) => json!({
                    "conversations": conversations
                }),
                Err(error) => database_error(error),
            }
        }

        _ => json!({
            "error": "Unknown conversation method."
        }),
    }
}

// --------------------------------------------------
// Database initialization
// --------------------------------------------------

fn initialize_database() -> Result<Database, String> {
    let mut args = std::env::args_os().skip(1);

    match args.next() {
        Some(flag) if flag == "--database-path" => {
            let path = args.next().ok_or("--database-path requires a path")?;

            if args.next().is_some() {
                return Err("Unexpected additional backend arguments.".into());
            }

            Database::open(std::path::PathBuf::from(path)).map_err(|error| error.to_string())
        }

        None => Database::open_default().map_err(|error| error.to_string()),

        Some(argument) => Err(format!(
            "Unknown backend argument: {}",
            argument.to_string_lossy()
        )),
    }
}

// --------------------------------------------------
// JSON-RPC output
// --------------------------------------------------

async fn write_json(stdout: &mut tokio::io::Stdout, value: &Value) -> Result<(), std::io::Error> {
    let mut output = serde_json::to_vec(value).map_err(std::io::Error::other)?;

    output.push(b'\n');

    stdout.write_all(&output).await?;
    stdout.flush().await?;

    Ok(())
}

// --------------------------------------------------
// Main
// --------------------------------------------------

#[tokio::main]
async fn main() {
    let database = match initialize_database() {
        Ok(database) => {
            eprintln!("EvolveAI database initialized.");
            database
        }
        Err(error) => {
            eprintln!("Database initialization failed: {error}");
            std::process::exit(1);
        }
    };

    let stdin = io::stdin();
    let mut lines = BufReader::new(stdin).lines();
    let mut stdout = io::stdout();

    loop {
        let line = match lines.next_line().await {
            Ok(Some(line)) => line,
            Ok(None) => break,
            Err(error) => {
                eprintln!("Input error: {error}");
                break;
            }
        };

        let request: Value = match serde_json::from_str(&line) {
            Ok(value) => value,
            Err(error) => {
                eprintln!("Invalid request: {error}");
                continue;
            }
        };

        let id = request.get("id").cloned().unwrap_or(Value::Null);

        let method = request.get("method").and_then(Value::as_str).unwrap_or("");

        let params = request.get("params").cloned().unwrap_or(Value::Null);

        let result = if method == "chat.send" {
            let (tx, mut rx) = mpsc::unbounded_channel::<String>();

            let chat = handle_chat(&params, &database, move |chunk| {
                let _ = tx.send(chunk);
            });

            tokio::pin!(chat);

            let chat_result = loop {
                tokio::select! {
                    result = &mut chat => {
                        // Flush any remaining buffered chunks.
                        while let Some(content) = rx.recv().await {
                            let notification = json!({
                                "jsonrpc": "2.0",
                                "method": "chat.chunk",
                                "params": {
                                    "id": id.clone(),
                                    "content": content
                                }
                            });

                            if let Err(error) =
                                write_json(&mut stdout, &notification).await
                            {
                                eprintln!("Streaming output error: {error}");
                            }
                        }

                        break result;
                    }

                    chunk = rx.recv() => {
                        match chunk {
                            Some(content) => {
                                let notification = json!({
                                    "jsonrpc": "2.0",
                                    "method": "chat.chunk",
                                    "params": {
                                        "id": id.clone(),
                                        "content": content
                                    }
                                });

                                if let Err(error) =
                                    write_json(&mut stdout, &notification).await
                                {
                                    eprintln!("Streaming output error: {error}");
                                    break json!({
                                        "error": "Could not write streaming response."
                                    });
                                }
                            }

                            None => {
                                break chat.await;
                            }
                        }
                    }
                }
            };

            chat_result
        } else if method == "context.summarize" {
            handle_summarize(&params, &database).await
        } else if method == "conversation.priorities" || method == "message.priority.update" {
            handle_priority_request(method, &params, &database)
        } else if method == "document.import" {
            handle_document_import(&params, &database)
        } else if method.starts_with("conversation.") {
            handle_conversation_request(method, &params, &database)
        } else if method.starts_with("context.") {
            handle_context_request(method, &params, &database)
        } else {
            match method {
                "hardware.scan" => {
                    let profile = evolveai_hardware::HardwareProfile::detect_all().await;

                    serde_json::to_value(profile).unwrap_or_else(|_| {
                        json!({
                            "error": "Hardware serialization failed."
                        })
                    })
                }

                "models.list" => handle_models_list().await,

                "system.ping" => json!({
                    "status": "ok",
                    "application": "EvolveAI"
                }),

                _ => json!({
                    "error": "Unknown method"
                }),
            }
        };

        let response = json!({
            "jsonrpc": "2.0",
            "id": id,
            "result": result
        });

        if let Err(error) = write_json(&mut stdout, &response).await {
            eprintln!("Output error: {error}");
            break;
        }
    }
}
