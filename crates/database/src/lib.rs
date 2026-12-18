mod connection;
mod context_items;
mod context_serialization;
mod contexts;
mod conversations;
mod error;
mod hardware;
mod paths;
mod schema;

pub use connection::Database;
pub use context_items::{ContextItem, ContextPriority};
pub use context_serialization::{deserialize_context, serialize_context};
pub use contexts::ConversationContext;
pub use conversations::{Conversation, ConversationMessage};
pub use error::DatabaseError;
pub use hardware::HardwareProfileRecord;
pub use paths::database_path;
pub use schema::CURRENT_SCHEMA_VERSION;
