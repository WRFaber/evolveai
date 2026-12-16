use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

use evolveai_database::{CURRENT_SCHEMA_VERSION, Database};
use evolveai_hardware::HardwareProfile;

fn temporary_database_path() -> PathBuf {
    let unique_id = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();

    std::env::temp_dir().join(format!(
        "evolveai_test_{}_{}.db",
        std::process::id(),
        unique_id
    ))
}

#[test]
fn saves_and_retrieves_hardware_profile() {
    let database = Database::open(":memory:").unwrap();

    let profile = HardwareProfile::detect();

    let id = database.save_hardware_profile(&profile).unwrap();

    assert!(id > 0);

    let retrieved = database.get_latest_hardware_profile().unwrap().unwrap();

    assert_eq!(retrieved.id, id);
    assert_eq!(retrieved.profile, profile);
}

#[test]
fn preserves_hardware_profile_history() {
    let database = Database::open(":memory:").unwrap();

    let first = HardwareProfile::detect();

    let first_id = database.save_hardware_profile(&first).unwrap();
    let second_id = database.save_hardware_profile(&first).unwrap();

    let profiles = database.list_hardware_profiles().unwrap();

    assert_eq!(profiles.len(), 2);
    assert!(second_id > first_id);
}

#[test]
fn returns_none_when_no_profiles_exist() {
    let database = Database::open(":memory:").unwrap();

    assert!(database.get_latest_hardware_profile().unwrap().is_none());
}

#[test]
fn initializes_hardware_profile_schema() {
    let database = Database::open(":memory:").unwrap();

    assert_eq!(
        database.schema_version().unwrap(),
        evolveai_database::CURRENT_SCHEMA_VERSION
    );

    assert!(database.list_hardware_profiles().unwrap().is_empty());
}

#[test]
fn persists_hardware_profile_across_database_reopens() {
    let path = temporary_database_path();
    let profile = HardwareProfile::detect();

    let saved_id;

    {
        let database = Database::open(&path).unwrap();

        saved_id = database.save_hardware_profile(&profile).unwrap();
    }

    {
        let database = Database::open(&path).unwrap();

        let retrieved = database.get_latest_hardware_profile().unwrap().unwrap();

        assert_eq!(retrieved.id, saved_id);
        assert_eq!(retrieved.profile, profile);
    }

    std::fs::remove_file(path).unwrap();
}

#[test]
fn reopening_database_preserves_existing_records() {
    let path = temporary_database_path();
    let profile = HardwareProfile::detect();

    {
        let database = Database::open(&path).unwrap();

        database.save_hardware_profile(&profile).unwrap();
    }

    {
        let database = Database::open(&path).unwrap();

        database.initialize().unwrap();

        let profiles = database.list_hardware_profiles().unwrap();

        assert_eq!(profiles.len(), 1);
        assert_eq!(profiles[0].profile, profile);
    }

    std::fs::remove_file(path).unwrap();
}

#[test]
fn initializes_schema_version_four() {
    let database = crate::Database::open(":memory:").unwrap();

    assert_eq!(database.schema_version().unwrap(), 4);
}

#[test]
fn preserves_messages_after_version_four_migration() {
    let database = crate::Database::open(":memory:").unwrap();

    let conversation = database
        .create_conversation(Some("Migration Test"))
        .unwrap();

    database
        .save_message(conversation.id, "user", "Original message")
        .unwrap();

    let messages = database.list_messages(conversation.id).unwrap();

    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].content, "Original message");
    assert_eq!(messages[0].tool_calls_json, None);
    assert_eq!(messages[0].tool_name, None);
}
