use std::time::{SystemTime, UNIX_EPOCH};

use evolveai_hardware::HardwareProfile;
use rusqlite::OptionalExtension;

use crate::{Database, DatabaseError};

/// A persisted hardware profile snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct HardwareProfileRecord {
    pub id: i64,
    pub created_at: i64,
    pub profile: HardwareProfile,
}

impl Database {
    /// Saves a new hardware profile snapshot.
    ///
    /// Previous snapshots are preserved.
    pub fn save_hardware_profile(&self, profile: &HardwareProfile) -> Result<i64, DatabaseError> {
        let profile_json = serde_json::to_string(profile)?;

        let created_at = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap_or_default()
            .as_secs()
            .min(i64::MAX as u64) as i64;

        self.connection.execute(
            "
            INSERT INTO hardware_profiles (created_at, profile_json)
            VALUES (?1, ?2)
            ",
            rusqlite::params![created_at, profile_json],
        )?;

        Ok(self.connection.last_insert_rowid())
    }

    /// Retrieves the most recently saved hardware profile.
    pub fn get_latest_hardware_profile(
        &self,
    ) -> Result<Option<HardwareProfileRecord>, DatabaseError> {
        let record = self
            .connection
            .query_row(
                "
            SELECT id, created_at, profile_json
            FROM hardware_profiles
            ORDER BY created_at DESC, id DESC
            LIMIT 1
            ",
                [],
                |row| {
                    Ok((
                        row.get::<_, i64>(0)?,
                        row.get::<_, i64>(1)?,
                        row.get::<_, String>(2)?,
                    ))
                },
            )
            .optional()?;

        record
            .map(|(id, created_at, json)| {
                Ok(HardwareProfileRecord {
                    id,
                    created_at,
                    profile: serde_json::from_str(&json)?,
                })
            })
            .transpose()
    }

    /// Retrieves all saved hardware profiles, newest first.
    pub fn list_hardware_profiles(&self) -> Result<Vec<HardwareProfileRecord>, DatabaseError> {
        let mut statement = self.connection.prepare(
            "
            SELECT id, created_at, profile_json
            FROM hardware_profiles
            ORDER BY created_at DESC, id DESC
            ",
        )?;

        let rows = statement.query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, i64>(1)?,
                row.get::<_, String>(2)?,
            ))
        })?;

        let mut profiles = Vec::new();

        for row in rows {
            let (id, created_at, json) = row?;

            profiles.push(HardwareProfileRecord {
                id,
                created_at,
                profile: serde_json::from_str(&json)?,
            });
        }

        Ok(profiles)
    }
}
