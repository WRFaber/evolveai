use directories::ProjectDirs;
use std::fs;
use std::path::PathBuf;

use crate::DatabaseError;

pub fn database_path() -> Result<PathBuf, DatabaseError> {
    let directories = ProjectDirs::from("com", "EvolveAI", "EvolveAI")
        .ok_or(DatabaseError::ApplicationDataDirectoryUnavailable)?;

    let data_dir = directories.data_local_dir();

    fs::create_dir_all(data_dir).map_err(DatabaseError::Io)?;

    Ok(data_dir.join("evolveai.db"))
}
