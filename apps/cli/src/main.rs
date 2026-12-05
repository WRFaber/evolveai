use clap::{Parser, Subcommand};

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

    /// Discover new open-weight models
    Research,

    /// Generate personalized recommendations
    Recommend,
}

fn main() {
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
            println!("Hardware scanning is not implemented yet.");
        }

        Commands::Research => {
            println!("Model discovery is not implemented yet.");
        }

        Commands::Recommend => {
            println!("Recommendations are not implemented yet.");
        }
    }
}
