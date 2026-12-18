use std::fmt;

#[derive(Debug)]
pub enum DatabaseError {
    Sqlite(rusqlite::Error),
    Io(std::io::Error),
    Serialization(serde_json::Error),
    ApplicationDataDirectoryUnavailable,
    UnsupportedSchemaVersion(i64),
    InvalidMessageRole(String),
    InvalidContextPriority(String),
}

impl fmt::Display for DatabaseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Sqlite(error) => write!(f, "Database error: {error}"),
            Self::Io(error) => write!(f, "Database filesystem error: {error}"),
            Self::Serialization(error) => {
                write!(f, "Database serialization error: {error}")
            }
            Self::ApplicationDataDirectoryUnavailable => {
                write!(f, "Unable to determine application data directory.")
            }
            Self::UnsupportedSchemaVersion(version) => {
                write!(f, "Unsupported database schema version: {version}")
            }
            Self::InvalidMessageRole(role) => {
                write!(f, "Invalid conversation message role: {role}")
            }
            Self::InvalidContextPriority(priority) => {
                write!(f, "Invalid context priority: {priority}")
            }
        }
    }
}

impl std::error::Error for DatabaseError {}

impl From<rusqlite::Error> for DatabaseError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Sqlite(error)
    }
}

impl From<std::io::Error> for DatabaseError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<serde_json::Error> for DatabaseError {
    fn from(error: serde_json::Error) -> Self {
        Self::Serialization(error)
    }
}
