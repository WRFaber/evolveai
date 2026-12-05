//! EvolveAI shared application engine.
//!
//! This library contains the functionality shared by the CLI
//! and future desktop application.

pub const VERSION: &str = env!("CARGO_PKG_VERSION");

pub fn application_name() -> &'static str {
    "EvolveAI"
}

pub fn tagline() -> &'static str {
    "Your local AI. Continuously evolving."
}
