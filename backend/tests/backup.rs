mod common;

use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use common::{card_bytes, found_time, old_storage_bytes};
use creature_journal_core::backup::{export_backup, import_backup, read_backup};
use creature_journal_core::collection::CollectionRef;
use creature_journal_core::journal::{CreatureStorage, JournalStore};
use creature_journal_core::{CoreError, Creature, DiscoverySyncStatus};
use serde_json::{json, Value};

fn creature(id: u16, name: &str) -> Creature {
    let data = card_bytes(name, 0x03, id, 0x01, "hello");
    let mut creature = Creature::from_bytes(&data).unwrap();
    creature.set_time(Some(found_time()));
    creature
}

fn journal_path(directory: &tempfile::TempDir) -> std::path::PathBuf {
    directory.path().join("journal.json")
}

#[test]
fn export_marks_finds_and_counts_collections_without_changing_original() {
    let directory = tempfile::tempdir().unwrap();
    let path = journal_path(&directory);
    let mut storage = CreatureStorage::open(&path);
    let reference = CollectionRef {
        slug: "bill8".into(),
        name: "Bills".into(),
        amount: 8,
    };
    let mut pending = creature(0xD08C, "Bill Cyber");
    pending.collections = vec![reference.clone()];
    storage.add_creature(pending).unwrap();
    let mut rejected = creature(0x5CF9, "Angry Bill");
    rejected.collections = vec![reference];
    rejected.found[0].sync_status = DiscoverySyncStatus::Rejected;
    storage.add_creature(rejected).unwrap();
    storage
        .store
        .merge_collections(&[json!({"slug": "bill8", "name": "Bills", "amount": 8})]);
    storage.store.save().unwrap();

    let exported = export_backup(&mut storage.store).unwrap();
    assert_eq!(exported["creatures"]["D08C"]["found"][0]["sync"], "counted");
    assert_eq!(
        exported["creatures"]["5CF9"]["found"][0]["sync"],
        "rejected"
    );
    assert_eq!(exported["collections"][0]["found"], 2);

    let saved: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(saved["creatures"]["D08C"]["found"][0]["sync"], "pending");
    assert!(saved["collections"][0].get("found").is_none());
}

#[test]
fn reads_current_and_legacy_backups() {
    let original = creature(0xD08C, "Bill Cyber");
    let current = json!({
        "version": 6,
        "player": {"player_id": "ABC123", "key": "test-key"},
        "creatures": {"D08C": original.to_json()}
    });
    let parsed = read_backup(&current.to_string()).unwrap();
    assert_eq!(parsed["player"]["player_id"], "ABC123");
    assert!(parsed["creatures"]["D08C"].is_object());

    let legacy = json!({
        "version": 2,
        "player_id": 0xABC123,
        "player_key": "test-key",
        "username": "Tester",
        "journal_id": "OLDJOURNAL",
        "creatures": [
            {"storage_bytes": BASE64.encode(old_storage_bytes(&original))},
            {"storage_bytes": "bm90IGEgY2FyZA=="}
        ]
    });
    let parsed = read_backup(&legacy.to_string()).unwrap();
    assert_eq!(parsed["player"]["player_id"], "ABC123");
    assert_eq!(parsed["player"]["key"], "test-key");
    assert_eq!(parsed["player"]["username"], "Tester");
    assert_eq!(parsed["player"]["journal_id"], "OLDJOURNAL");
    assert_eq!(parsed["creatures"].as_object().unwrap().len(), 1);
    assert_eq!(parsed["creatures"]["D08C"]["found"][0]["sync"], "counted");

    let version_one = json!({"version": 1, "creatures": []}).to_string();
    let parsed = read_backup(&version_one).unwrap();
    assert!(parsed.get("player").is_none());
}

#[test]
fn rejects_invalid_and_unsupported_backups() {
    assert!(matches!(
        read_backup("hello world"),
        Err(CoreError::Json(_))
    ));
    assert!(matches!(
        read_backup("{}"),
        Err(CoreError::InvalidBackup(_))
    ));
    assert!(matches!(
        read_backup(&json!({"version": 99, "creatures": []}).to_string()),
        Err(CoreError::UnsupportedBackupVersion(99))
    ));
}

#[test]
fn import_replaces_creatures_player_and_settings() {
    let directory = tempfile::tempdir().unwrap();
    let path = journal_path(&directory);
    let mut storage = CreatureStorage::open(&path);
    storage.add_creature(creature(0x0001, "Old Bill")).unwrap();
    storage
        .store
        .update_settings(
            json!({"autosave": true, "card_size": 4})
                .as_object()
                .unwrap()
                .clone(),
        )
        .unwrap();
    storage
        .store
        .player_mut()
        .insert("player_id".into(), json!("111111"));
    storage.store.save().unwrap();

    let original = creature(0xD08C, "Bill Cyber");
    let legacy = json!({
        "version": 2,
        "player_id": 0xABC123,
        "player_key": "new-key",
        "creatures": [
            {"storage_bytes": BASE64.encode(old_storage_bytes(&original))}
        ]
    })
    .to_string();
    let count = import_backup(&mut storage.store, &legacy).unwrap();
    assert_eq!(count, 1);

    let saved: Value = serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
    assert_eq!(saved["player"]["player_id"], "ABC123");
    assert_eq!(saved["player"]["key"], "new-key");
    assert!(saved["creatures"].get("0001").is_none());
    assert!(saved["creatures"].get("D08C").is_some());
    assert!(saved.get("settings").is_none());
}

#[test]
fn settings_are_persisted_and_null_removes_values() {
    let directory = tempfile::tempdir().unwrap();
    let path = journal_path(&directory);
    let mut store = JournalStore::open(&path);
    let updated = store
        .update_settings(
            json!({
                "autosave": true,
                "card_size": 3,
                "sync_with_creaturedex": false,
                "scan_unverified": true
            })
            .as_object()
            .unwrap()
            .clone(),
        )
        .unwrap();
    assert_eq!(updated["autosave"], true);
    assert_eq!(updated["card_size"], 3);
    assert_eq!(updated["sync_with_creaturedex"], false);
    assert_eq!(updated["scan_unverified"], true);

    let reopened = JournalStore::open(&path);
    assert_eq!(reopened.settings()["card_size"], 3);
    let updated = store
        .update_settings(json!({"autosave": null}).as_object().unwrap().clone())
        .unwrap();
    assert!(updated.get("autosave").is_none());
    assert_eq!(updated["card_size"], 3);
}

#[test]
fn export_of_empty_journal_is_importable() {
    let directory = tempfile::tempdir().unwrap();
    let path = journal_path(&directory);
    let mut store = JournalStore::open(&path);
    let exported = export_backup(&mut store).unwrap();
    assert!(exported["creatures"].is_object());
    assert_eq!(import_backup(&mut store, &exported.to_string()).unwrap(), 0);
}
