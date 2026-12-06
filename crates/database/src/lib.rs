//! EvolveAI local database.
//!
//! Provides lightweight SQLite persistence for local application data.

mod connection;
mod error;
mod hardware;
mod paths;
mod schema;

pub use connection::Database;
pub use error::DatabaseError;
pub use hardware::HardwareProfileRecord;
pub use paths::database_path;
pub use schema::CURRENT_SCHEMA_VERSION;
