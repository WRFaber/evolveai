use clap::{Parser, Subcommand};
use evolveai_discovery::{
    DiscoveryFilters, DiscoverySort, RankingBasis, discover_diverse_models, discover_models,
    rank_models, research_model,
};
use evolveai_hardware::HardwareProfile;
use evolveai_model_manager::{LocalModel, format_model_size, list_ollama_models};
use evolveai_research::{ResearchGoal, research_goal};
use evolveai_runtimes::{detect_ollama, detect_ollama_executable, validate_endpoint};
use serde_json;

use evolveai_agent::Agent;
use evolveai_capabilities::{CapabilityDispatcher, CapabilityRegistry, register_all_capabilities};
use evolveai_llm::{LlmMessage, OllamaLlmClient};
use std::io::{self, Write};

#[derive(Parser)]
#[command(
    name = "evolveai",
    version,
    about = "Your local AI. Continuously evolving."
)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Display application information
    Info,

    /// Scan local hardware
    Scan,

    /// Display locally installed AI models
    Models {
        /// Local Ollama API endpoint
        #[arg(long, default_value = "http://127.0.0.1:11434")]
        endpoint: String,
    },

    /// Discover public open-weight models
    Research {
        /// Maximum number of models to retrieve (1–100)
        #[arg(long, default_value_t = 10)]
        limit: usize,

        /// Sort by recent updates or downloads
        #[arg(
            long,
            default_value = "recent",
            value_parser = ["recent", "downloads", "likes", "trending"]
        )]
        sort: String,

        /// Minimum download count
        #[arg(long, default_value_t = 100)]
        min_downloads: u64,

        /// Minimum community likes
        #[arg(long, default_value_t = 1)]
        min_likes: u64,

        /// Include models beyond text generation
        #[arg(long)]
        all_tasks: bool,

        /// Research objective
        #[arg(long, default_value = "general")]
        goal: String,
    },

    /// Generate personalized recommendations
    Recommend,

    /// Start an interactive local AI agent
    Chat {
        #[arg(long, default_value = "gemma4:26b-a4b")]
        model: String,

        #[arg(long, default_value = "http://127.0.0.1:11434")]
        endpoint: String,
    },
}

async fn run_chat(model: String, endpoint: String) {
    println!();
    println!("EvolveAI Agent");
    println!("==============");
    println!("Model: {model}");
    println!("Type 'exit' to quit.");
    println!();

    let llm = match OllamaLlmClient::new(&endpoint) {
        Ok(client) => client,
        Err(error) => {
            eprintln!("Could not initialize Ollama: {error}");
            return;
        }
    };

    let mut registry = CapabilityRegistry::new();
    register_all_capabilities(&mut registry);

    let dispatcher = CapabilityDispatcher::new(registry);

    let agent = Agent::new(Box::new(llm), dispatcher, model);

    let mut messages = Vec::<LlmMessage>::new();

    loop {
        print!("You: ");

        if let Err(error) = io::stdout().flush() {
            eprintln!("Input error: {error}");
            break;
        }

        let mut input = String::new();

        match io::stdin().read_line(&mut input) {
            Ok(0) => break,
            Ok(_) => {}
            Err(error) => {
                eprintln!("Input error: {error}");
                break;
            }
        }

        let input = input.trim();

        if input.eq_ignore_ascii_case("exit") || input.eq_ignore_ascii_case("quit") {
            break;
        }

        if input.is_empty() {
            continue;
        }

        messages.push(LlmMessage {
            role: "user".to_string(),
            content: input.to_string(),
            tool_calls: Vec::new(),
            tool_name: None,
        });

        match agent.chat(&mut messages).await {
            Ok(response) => {
                println!();
                println!("EvolveAI: {response}");
                println!();
            }
            Err(error) => {
                eprintln!("Agent error: {error}");
            }
        }
    }

    println!("EvolveAI session ended.");
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    match cli.command {
        Commands::Info => {
            println!(
                "{} v{}",
                evolveai_core::application_name(),
                evolveai_core::VERSION
            );

            println!("{}", evolveai_core::tagline());
            println!("Privacy-first local AI improvement.");
        }

        Commands::Scan => {
            let profile = HardwareProfile::detect_all().await;

            match evolveai_database::Database::open_default() {
                Ok(database) => match database.save_hardware_profile(&profile) {
                    Ok(id) => println!("Hardware profile saved locally (ID: {id})."),
                    Err(error) => {
                        eprintln!("Warning: Could not save hardware profile: {error}");
                    }
                },
                Err(error) => {
                    eprintln!("Warning: Could not open local database: {error}");
                }
            };
            println!();
            println!("EvolveAI Hardware Scan");
            println!("======================");

            println!();
            println!("SYSTEM");
            println!("Operating System: {}", profile.operating_system);
            println!(
                "OS Version: {}",
                profile.os_version.as_deref().unwrap_or("Unknown")
            );
            println!(
                "Kernel Version: {}",
                profile.kernel_version.as_deref().unwrap_or("Unknown")
            );
            println!(
                "Hostname: {}",
                profile.hostname.as_deref().unwrap_or("Unknown")
            );
            println!("Architecture: {}", profile.cpu_architecture);

            println!();
            println!("PROCESSOR");
            println!("CPU: {}", profile.cpu_brand);
            println!("Logical CPUs: {}", profile.logical_cpu_count);
            println!(
                "Physical Cores: {}",
                profile
                    .physical_cpu_cores
                    .map(|cores| cores.to_string())
                    .unwrap_or_else(|| "Unknown".to_string())
            );

            println!();
            println!("MEMORY");
            println!(
                "Total RAM: {:.2} GB",
                profile.total_memory_bytes as f64 / 1_073_741_824.0
            );
            println!(
                "Available RAM: {:.2} GB",
                profile.available_memory_bytes as f64 / 1_073_741_824.0
            );

            println!();
            println!("STORAGE");

            if profile.storage_volumes.is_empty() {
                println!("No accessible storage volumes detected.");
            } else {
                for (index, volume) in profile.storage_volumes.iter().enumerate() {
                    println!();
                    println!("Volume {}: {}", index + 1, volume.mount_point);
                    println!("Name: {}", volume.name);
                    println!("Filesystem: {}", volume.file_system);
                    println!("Disk Type: {}", volume.disk_kind);
                    println!(
                        "Total Capacity: {:.2} GB",
                        volume.total_space_bytes as f64 / 1_073_741_824.0
                    );
                    println!(
                        "Available Capacity: {:.2} GB",
                        volume.available_space_bytes as f64 / 1_073_741_824.0
                    );
                    println!(
                        "Removable: {}",
                        if volume.is_removable { "Yes" } else { "No" }
                    );
                }
            }

            println!();
            println!("GRAPHICS PROCESSORS");

            if profile.gpus.is_empty() {
                println!("No graphics adapters detected.");
            } else {
                for (index, gpu) in profile.gpus.iter().enumerate() {
                    println!();
                    println!("GPU {}: {}", index + 1, gpu.name);
                    println!("Manufacturer: {}", gpu.manufacturer);
                    println!("Vendor ID: {:#06X}", gpu.vendor_id);
                    println!("Device ID: {:#06X}", gpu.device_id);
                    println!("Type: {:?}", gpu.device_type);
                    println!("Available Backends:");

                    for backend in &gpu.available_backends {
                        println!("  - {}", backend);
                    }

                    println!("Driver: {}", gpu.driver.as_deref().unwrap_or("Unknown"));

                    println!(
                        "Driver Information: {}",
                        gpu.driver_info.as_deref().unwrap_or("Unknown")
                    );

                    match gpu.dedicated_vram_bytes {
                        Some(bytes) => {
                            println!("Dedicated VRAM: {:.2} GB", bytes as f64 / 1_073_741_824.0)
                        }
                        None => println!("Dedicated VRAM: Not available"),
                    }
                }
            }

            println!();
            println!("Scan completed successfully.");
            println!("All hardware information was collected locally.");
            println!("No data transmitted.");
        }

        Commands::Models { endpoint } => {
            println!();
            println!("EvolveAI Local Model Inventory");
            println!("==============================");

            let endpoint = match validate_endpoint(&endpoint) {
                Ok(endpoint) => endpoint,
                Err(error) => {
                    eprintln!("Invalid endpoint: {error}");
                    return;
                }
            };

            let executable = detect_ollama_executable();

            match &executable {
                Some(path) => {
                    println!("Windows Installation: Detected");
                    println!("Executable: {}", path.display());
                }
                None => {
                    println!("Windows Installation: Not detected");
                }
            }

            let runtime = match detect_ollama(&endpoint).await {
                Ok(runtime) => runtime,
                Err(error) => {
                    println!();
                    println!("Ollama is unavailable.");
                    println!("Endpoint: {endpoint}");
                    println!("Reason: {error}");
                    return;
                }
            };

            println!("Runtime Status: Available");
            println!("Runtime: Ollama");
            println!(
                "Version: {}",
                runtime.version.as_deref().unwrap_or("Unknown")
            );
            println!("Endpoint: {}", runtime.endpoint);

            let mut registry = CapabilityRegistry::new();
            register_all_capabilities(&mut registry);

            let dispatcher = CapabilityDispatcher::new(registry);

            let input = serde_json::json!({
                "endpoint": runtime.endpoint
            });

            match dispatcher.execute("models.list", input).await {
                Ok(result) => {
                    let models: Vec<evolveai_model_manager::LocalModel> =
                        match serde_json::from_value(result) {
                            Ok(models) => models,
                            Err(error) => {
                                eprintln!("Unable to interpret model inventory: {error}");
                                return;
                            }
                        };

                    println!();
                    println!("Installed Models: {}", models.len());

                    if models.is_empty() {
                        println!("No locally installed models were found.");
                    } else {
                        for (index, model) in models.iter().enumerate() {
                            println!();
                            println!("Model {}: {}", index + 1, model.name);
                            println!("Identifier: {}", model.model_id);
                            println!("Size: {}", format_model_size(model.size_bytes));
                            println!("Format: {}", model.format.as_deref().unwrap_or("Unknown"));
                            println!("Family: {}", model.family.as_deref().unwrap_or("Unknown"));
                            println!(
                                "Parameters: {}",
                                model.parameter_size.as_deref().unwrap_or("Unknown")
                            );
                            println!(
                                "Quantization: {}",
                                model.quantization_level.as_deref().unwrap_or("Unknown")
                            );
                        }
                    }
                }
                Err(error) => {
                    println!();
                    println!("Runtime Status: Unavailable");
                    println!("Ollama is unavailable.");
                    println!("Endpoint: {endpoint}");
                    println!("Reason: {error}");

                    if executable.is_some() {
                        println!("Ollama appears installed but its API is unavailable.");
                    } else {
                        println!("Ollama may be running through Docker or another deployment.");
                    }

                    return;
                }
            }

            println!();
            println!("Inventory collected locally.");
            println!("No model downloads or modifications performed.");
            println!("No data transmitted.");
        }

        Commands::Research {
            limit,
            sort,
            min_downloads,
            min_likes,
            all_tasks,
            goal,
        } => {
            use evolveai_discovery::{DiscoveryFilters, DiscoverySort, discover_models};

            println!();
            println!("EvolveAI Model Research");
            println!("=======================");
            println!("Source: Hugging Face");
            println!();

            let sort_strategy = match sort.as_str() {
                "downloads" => DiscoverySort::Downloads,
                "likes" => DiscoverySort::Likes,
                "trending" => DiscoverySort::Trending,
                _ => DiscoverySort::Recent,
            };
            let filters = DiscoveryFilters {
                minimum_downloads: min_downloads,
                minimum_likes: min_likes,
                text_generation_only: !all_tasks,
            };

            println!("Objective: {}", goal);
            println!("Discovering performance evidence...");
            println!();

            let goal_profile = ResearchGoal::from_str(&goal);

            match research_goal(goal_profile, 10).await {
                Ok(report) => {
                    println!("WEB RESEARCH RESULTS");
                    println!("====================");

                    if report.sources.is_empty() {
                        println!("No external benchmark sources found.");
                        println!("Continuing with Hugging Face discovery.");
                    } else {
                        for (index, source) in report.sources.iter().enumerate() {
                            println!();
                            println!("Source #{}", index + 1);
                            println!("Provider: {}", source.provider);
                            println!("Title: {}", source.title);
                            println!("URL: {}", source.url);
                            println!("Search: {}", source.query);
                            println!("Evidence: {}", source.snippet);
                        }

                        println!();
                        println!("Sources discovered: {}", report.sources.len());
                    }
                }
                Err(error) => {
                    eprintln!("Web research unavailable: {error}");
                    eprintln!("Continuing without external benchmark evidence.");
                }
            }

            println!();
            println!("Starting Hugging Face model discovery...");
            println!();

            println!();

            match discover_models(limit, sort_strategy, filters).await {
                Ok(models) => {
                    if models.is_empty() {
                        println!("No models matched your discovery filters.");
                        return;
                    }

                    let rankings = rank_models(&models, &[]);

                    println!("Models discovered: {}", models.len());
                    println!("Sort: {}", sort);
                    println!("Minimum downloads: {}", min_downloads);
                    println!("Minimum likes: {}", min_likes);
                    println!("Text generation only: {}", !all_tasks);
                    println!();

                    for (index, ranking) in rankings.iter().enumerate() {
                        let model = match models
                            .iter()
                            .find(|model| model.model_id == ranking.model_id)
                        {
                            Some(model) => model,
                            None => continue,
                        };

                        println!("========================================");
                        println!("RANK #{}", index + 1);
                        println!("========================================");

                        println!("Model: {}", model.model_id);
                        println!("Repository: https://huggingface.co/{}", model.model_id);

                        println!();
                        println!("QUALITY");

                        println!("Overall Score: {:.2}/100", ranking.overall_score);

                        println!(
                            "Ranking Basis: {}",
                            match ranking.ranking_basis {
                                RankingBasis::Benchmarked => "Benchmark-supported",
                                RankingBasis::PopularityOnly => "Popularity-only",
                            }
                        );

                        println!(
                            "Benchmark Average: {}",
                            ranking
                                .benchmark_score
                                .map(|score| format!("{:.2}/100", score))
                                .unwrap_or_else(|| "Not available".to_string())
                        );

                        println!("Popularity Score: {:.2}/100", ranking.popularity_score);

                        println!();
                        println!("POPULARITY");

                        println!(
                            "Downloads: {}",
                            model
                                .downloads
                                .map(|value| value.to_string())
                                .unwrap_or_else(|| "Unknown".to_string())
                        );

                        println!(
                            "Likes: {}",
                            model
                                .likes
                                .map(|value| value.to_string())
                                .unwrap_or_else(|| "Unknown".to_string())
                        );

                        println!(
                            "Trending Score: {}",
                            model
                                .trending_score
                                .map(|value| value.to_string())
                                .unwrap_or_else(|| "Unknown".to_string())
                        );

                        println!();
                        println!("MODEL INFORMATION");

                        println!("Author: {}", model.author.as_deref().unwrap_or("Unknown"));

                        println!(
                            "Task: {}",
                            model.pipeline_tag.as_deref().unwrap_or("Unknown")
                        );

                        println!(
                            "Library: {}",
                            model.library_name.as_deref().unwrap_or("Unknown")
                        );

                        println!(
                            "Last Updated: {}",
                            model.last_modified.as_deref().unwrap_or("Unknown")
                        );

                        println!();
                        println!("BENCHMARK EVIDENCE");

                        if ranking.benchmarks.is_empty() {
                            println!("No normalized benchmark results available.");
                        } else {
                            for benchmark in &ranking.benchmarks {
                                println!("Benchmark: {}", benchmark.benchmark_name);
                                println!(
                                    "Score: {:.2}/{:.2}",
                                    benchmark.score, benchmark.max_score
                                );
                                println!("Source: {}", benchmark.source_url);
                            }
                        }

                        match research_model(&model.model_id).await {
                            Ok(research) => {
                                if let Some(data) = research.benchmark_data {
                                    println!();
                                    println!("RAW BENCHMARK METADATA");
                                    println!("{:#}", data);
                                }
                            }
                            Err(error) => {
                                println!("Additional research unavailable: {error}");
                            }
                        }

                        println!();
                    }

                    println!("========================================");
                    println!("Research completed.");
                    println!("No models were downloaded or modified.");
                }

                Err(error) => {
                    eprintln!("Model research failed: {error}");
                    eprintln!("Check your internet connection and try again.");
                }
            }
        }

        Commands::Recommend => {
            println!();
            println!("========================================");
            println!("       EVOLVEAI RECOMMENDATIONS");
            println!("========================================");

            // Detect hardware locally.
            println!("\nInspecting hardware...");
            let profile = HardwareProfile::detect_all().await;

            // Read local Ollama inventory.
            println!("Inspecting installed models...");
            let installed = match list_ollama_models("http://127.0.0.1:11434").await {
                Ok(models) => models,
                Err(error) => {
                    println!("Ollama inventory unavailable: {error}");
                    println!("Continuing without installed-model comparisons.");
                    Vec::new()
                }
            };

            // Discover public models.

            // Discover models across multiple sources.
            println!("Discovering models across Hugging Face...");

            let discovered = match discover_diverse_models(
                40,
                DiscoveryFilters {
                    minimum_downloads: 0,
                    minimum_likes: 0,
                    text_generation_only: true,
                },
            )
            .await
            {
                Ok(models) => models,
                Err(error) => {
                    eprintln!("Model discovery failed: {error}");
                    return;
                }
            };

            if discovered.is_empty() {
                println!("No models were discovered.");
                return;
            }

            println!("Discovered {} unique models.", discovered.len());

            // Research a manageable shortlist.
            let mut candidates = Vec::new();

            for model in discovered.into_iter().take(40) {
                print!("Researching {}...", model.model_id);

                let research = match research_model(&model.model_id).await {
                    Ok(details) => Some(details),
                    Err(error) => {
                        println!(" unavailable ({error})");
                        None
                    }
                };

                if research.is_some() {
                    println!(" done");
                }

                candidates.push((model, research));
            }

            // Generate local recommendations.
            let report =
                evolveai_recommendations::build_recommendations(&profile, &installed, candidates);

            println!("\nHARDWARE");
            println!("--------");
            println!("{}", report.hardware_summary);

            println!("\nINSTALLED MODELS");
            println!("----------------");

            if report.installed_models.is_empty() {
                println!("No accessible Ollama models found.");
            } else {
                for model in &report.installed_models {
                    println!(
                        "{} ({})",
                        model.name,
                        evolveai_model_manager::format_model_size(model.size_bytes)
                    );
                }
            }

            println!("\nTOP RECOMMENDATIONS");
            println!("-------------------");

            for (index, recommendation) in report.recommendations.iter().take(10).enumerate() {
                println!("\n{}. {}", index + 1, recommendation.model_id);

                println!("   Compatibility: {:?}", recommendation.compatibility.level);

                if let Some(memory) = recommendation.compatibility.estimated_memory_bytes {
                    println!(
                        "   Estimated memory: {}",
                        evolveai_compatibility::format_memory(memory)
                    );
                }

                if let Some(parameters) = recommendation.compatibility.parameter_count {
                    println!("   Parameters: {:.1}B", parameters as f64 / 1_000_000_000.0);
                }

                println!("   Downloads: {}", recommendation.downloads.unwrap_or(0));

                println!("   Likes: {}", recommendation.likes.unwrap_or(0));

                println!("   {}", recommendation.reason);

                println!(
                    "   Already installed: {}",
                    if recommendation.already_installed {
                        "Yes"
                    } else {
                        "No"
                    }
                );

                println!("   https://huggingface.co/{}", recommendation.model_id);
            }

            println!("\n========================================");
            println!("Recommendation analysis completed.");
            println!("No models were downloaded or modified.");
            println!("Hardware and inventory data stayed local.");
        }

        Commands::Chat { model, endpoint } => {
            run_chat(model, endpoint).await;
        }
    }
}
