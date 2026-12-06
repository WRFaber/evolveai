use clap::{Parser, Subcommand};
use evolveai_hardware::HardwareProfile;
use evolveai_model_manager::{format_model_size, list_ollama_models};
use evolveai_runtimes::{detect_ollama, detect_ollama_executable, validate_endpoint};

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

    /// Discover new open-weight models
    Research,

    /// Generate personalized recommendations
    Recommend,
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

            println!();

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

            match list_ollama_models(&runtime.endpoint).await {
                Ok(models) => {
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

        Commands::Research => {
            println!("Model discovery is not implemented yet.");
        }

        Commands::Recommend => {
            println!("Recommendations are not implemented yet.");
        }
    }
}
