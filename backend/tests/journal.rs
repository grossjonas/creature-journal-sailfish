mod common;

use common::{card, found_time, old_storage_bytes};
use creature_journal_core::{Creature, CreatureStorage, DiscoverySyncStatus, Event, JournalStore};
use serde_json::json;
use std::fs;

#[test]
fn fresh_store_is_empty_until_saved() {
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join(JournalStore::FILE_NAME);
    let mut store = JournalStore::open(&file);
    assert!(store.creatures().is_none());
    assert!(!file.exists());
    store
        .player_mut()
        .insert("player_id".into(), json!("ABC123"));
    store.save().unwrap();
    let saved: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(saved["version"], 6);
    assert_eq!(saved["player"]["player_id"], "ABC123");
    let mut reopened = JournalStore::open(&file);
    assert_eq!(reopened.player_mut()["player_id"], "ABC123");
}

#[test]
fn broken_file_starts_empty() {
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join(JournalStore::FILE_NAME);
    fs::write(&file, "this is not json").unwrap();
    let store = JournalStore::open(&file);
    assert!(store.creatures().is_none());
}

#[test]
fn storage_writes_and_reads_new_format() {
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join(JournalStore::FILE_NAME);
    let mut storage = CreatureStorage::open(&file);
    let mut creature = Creature::from_bytes(&card()).unwrap();
    creature.set_time(Some(found_time()));
    creature.found[0].set_event_id(Some("39c3"));
    creature.found[0].uid = Some("04A1B2C3".into());
    creature.found[0].reads = Some(7);
    creature.found[0].sync_status = DiscoverySyncStatus::Counted;
    storage.add_creature(creature.clone()).unwrap();
    let saved: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    let entry = &saved["creatures"]["D08C"];
    assert!(!entry["card"].as_str().unwrap().is_empty());
    assert_eq!(entry["found"][0]["event_id"], "39C3");
    assert_eq!(entry["found"][0]["uid"], "04A1B2C3");
    assert_eq!(entry["found"][0]["reads"], 7);
    assert_eq!(entry["found"][0]["sync"], "counted");
    let restored = CreatureStorage::open(&file);
    let loaded = restored.get_creature("D08C").unwrap();
    assert_eq!(loaded.name(), creature.name());
    assert_eq!(loaded.time(), Some(found_time()));
    assert_eq!(loaded.found[0].sync_status, DiscoverySyncStatus::Counted);
}

#[test]
fn storage_loads_old_string_entries_and_skips_invalid_ones() {
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join(JournalStore::FILE_NAME);
    let mut creature = Creature::from_bytes(&card()).unwrap();
    creature.set_time(Some(found_time()));
    creature.found[0].sync_status = DiscoverySyncStatus::Counted;
    let old = base64::Engine::encode(
        &base64::engine::general_purpose::STANDARD,
        old_storage_bytes(&creature),
    );
    fs::write(
        &file,
        serde_json::to_string(&json!({
            "version": 6,
            "creatures": {
                "D08C": old,
                "BAD1": {"card": base64::Engine::encode(&base64::engine::general_purpose::STANDARD, vec![0u8; 10])}
            }
        }))
        .unwrap(),
    )
    .unwrap();
    let storage = CreatureStorage::open(&file);
    assert_eq!(storage.count(), 1);
    let loaded = storage.get_creature("D08C").unwrap();
    assert_eq!(loaded.name(), "Bill Cyber");
    assert_eq!(loaded.time(), Some(found_time()));
    assert_eq!(loaded.found[0].sync_status, DiscoverySyncStatus::Counted);
}

#[test]
fn fill_in_events_names_only_counted_discoveries_without_an_event() {
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join(JournalStore::FILE_NAME);
    let mut storage = CreatureStorage::open(&file);
    let mut creature = Creature::from_bytes(&card()).unwrap();
    creature.set_time(Some(found_time()));
    let mut counted = creature.found[0].clone();
    counted.sync_status = DiscoverySyncStatus::Counted;
    counted.event_id = None;
    let mut pending = counted.clone();
    pending.sync_status = DiscoverySyncStatus::Pending;
    let mut existing = counted.clone();
    existing.event_id = Some("OLD1".into());
    creature.found = vec![counted, pending, existing];
    storage.add_creature(creature).unwrap();
    let event = Event::from_json(
        &json!({
            "event_id": "39C3",
            "record_from": "2026-09-15T00:00:00",
            "record_until": "2026-09-21T23:59:59",
            "about": {"name": "Test event"}
        }),
        false,
    )
    .unwrap();
    assert_eq!(storage.fill_in_events(&[event]).unwrap(), 1);
    let restored = CreatureStorage::open(&file);
    let found = &restored.get_creature("D08C").unwrap().found;
    assert_eq!(found[0].event_id.as_deref(), Some("39C3"));
    assert_eq!(found[1].event_id, None);
    assert_eq!(found[2].event_id.as_deref(), Some("OLD1"));
}

#[test]
fn storage_removes_and_finds_pending_creatures() {
    let directory = tempfile::tempdir().unwrap();
    let file = directory.path().join(JournalStore::FILE_NAME);
    let mut storage = CreatureStorage::open(&file);
    let mut waiting = Creature::from_bytes(&card()).unwrap();
    waiting.set_time(Some(found_time()));
    storage.add_creature(waiting).unwrap();
    assert_eq!(storage.pending_creatures().len(), 1);
    storage.remove_creature("D08C").unwrap();
    assert_eq!(storage.count(), 0);
    let saved: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(&file).unwrap()).unwrap();
    assert_eq!(saved["creatures"].as_object().unwrap().len(), 0);
}
