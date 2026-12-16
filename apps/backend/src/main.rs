use evolveai_agent::Agent;
use evolveai_capabilities::{CapabilityDispatcher, CapabilityRegistry, register_all_capabilities};
use evolveai_database::Database;
use evolveai_llm::{LlmMessage, OllamaLlmClient};

use serde_json::{Value, json};
use tokio::io::{self, AsyncBufReadExt, AsyncWriteExt, BufReader};
use tokio::sync::mpsc;

const OLLAMA_ENDPOINT: &str = "http://127.0.0.1:11434";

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

    let input_messages = match params.get("messages").and_then(Value::as_array) {
        Some(messages) if !messages.is_empty() => messages,
        _ => {
            return json!({
                "error": "At least one conversation message is required."
            });
        }
    };

    let mut messages = Vec::new();

    for message in input_messages {
        let role = match message.get("role").and_then(Value::as_str) {
            Some(role) if matches!(role, "system" | "user" | "assistant") => role.to_string(),
            _ => {
                return json!({
                    "error": "Invalid message role."
                });
            }
        };

        let content = match message.get("content").and_then(Value::as_str) {
            Some(content) => content.to_string(),
            None => {
                return json!({
                    "error": "Every message must contain string content."
                });
            }
        };

        messages.push(LlmMessage {
            role,
            content,
            tool_calls: Vec::new(),
            tool_name: None,
        });
    }

    // Resolve the conversation. Older frontend clients that do not
    // provide an ID automatically receive a new persistent conversation.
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

    // Save only the latest user message. The frontend currently sends
    // the entire conversation with every request.
    let latest_user_message = messages.iter().rev().find(|message| message.role == "user");

    let Some(user_message) = latest_user_message else {
        return json!({
            "error": "A user message is required."
        });
    };

    if let Err(error) = database.save_message(conversation_id, "user", &user_message.content) {
        return database_error(error);
    }

    let llm = match OllamaLlmClient::new(OLLAMA_ENDPOINT) {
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

    match agent.chat_stream(&mut messages, &mut on_chunk).await {
        Ok(content) => {
            // Only completed assistant responses are saved.
            if let Err(error) = database.save_message(conversation_id, "assistant", &content) {
                return json!({
                    "error": format!(
                        "Assistant response generated but could not be saved: {error}"
                    ),
                    "content": content,
                    "conversation_id": conversation_id
                });
            }

            json!({
                "content": content,
                "conversation_id": conversation_id
            })
        }
        Err(error) => json!({
            "error": error,
            "conversation_id": conversation_id
        }),
    }
}

// --------------------------------------------------
// Model inventory
// --------------------------------------------------

async fn handle_models_list() -> Value {
    match evolveai_model_manager::list_ollama_models(OLLAMA_ENDPOINT).await {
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
        } else if method.starts_with("conversation.") {
            handle_conversation_request(method, &params, &database)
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
