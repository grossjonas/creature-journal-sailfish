use crate::creature::Creature;
use crate::error::CoreError;
use crate::journal::{CreatureStorage, JournalStore};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde_json::{json, Map, Value};
use std::collections::BTreeMap;

pub fn read_backup(content: &str) -> Result<Map<String, Value>, CoreError> {
    let value: Value = serde_json::from_str(content)?;
    let object = value
        .as_object()
        .cloned()
        .ok_or_else(|| CoreError::InvalidBackup("not an object".into()))?;
    match object.get("creatures") {
        Some(Value::Object(_)) => Ok(object),
        Some(Value::Array(entries)) => read_old_backup(&object, entries),
        _ => Err(CoreError::InvalidBackup("no creatures".into())),
    }
}

fn read_old_backup(
    backup: &Map<String, Value>,
    entries: &[Value],
) -> Result<Map<String, Value>, CoreError> {
    let version = backup.get("version").and_then(Value::as_i64).unwrap_or(-1);
    if version != 1 && version != 2 {
        return Err(CoreError::UnsupportedBackupVersion(version));
    }

    let mut creatures = Map::new();
    for entry in entries {
        let Some(encoded) = entry.get("storage_bytes").and_then(Value::as_str) else {
            continue;
        };
        let Ok(bytes) = BASE64.decode(encoded) else {
            continue;
        };
        let Ok(creature) = Creature::from_storage_bytes(&bytes) else {
            continue;
        };
        creatures.insert(creature.creature_id_hex(), creature.to_json());
    }

    let mut player = Map::new();
    match backup.get("player_id") {
        Some(Value::Number(number)) => {
            if let Some(id) = number.as_u64() {
                player.insert("player_id".into(), json!(format!("{id:06X}")));
            }
        }
        Some(Value::String(id)) => {
            player.insert("player_id".into(), json!(id));
        }
        _ => {}
    }
    for (field, key) in [
        ("key", "player_key"),
        ("username", "username"),
        ("journal_id", "journal_id"),
    ] {
        if let Some(value) = backup.get(key).filter(|value| !value.is_null()) {
            player.insert(field.into(), value.clone());
        }
    }

    let mut result = Map::new();
    result.insert("version".into(), json!(JournalStore::VERSION));
    if !player.is_empty() {
        result.insert("player".into(), Value::Object(player));
    }
    result.insert("creatures".into(), Value::Object(creatures));
    Ok(result)
}

pub fn mark_finds_sent(journal: &mut Value) {
    let Some(creatures) = journal.get_mut("creatures").and_then(Value::as_object_mut) else {
        return;
    };
    for creature in creatures.values_mut() {
        let Some(found) = creature.get_mut("found").and_then(Value::as_array_mut) else {
            continue;
        };
        for discovery in found {
            let Some(object) = discovery.as_object_mut() else {
                continue;
            };
            if object.get("sync").and_then(Value::as_str) != Some("rejected") {
                object.insert("sync".into(), json!("counted"));
            }
        }
    }
}

pub fn add_collection_progress(journal: &mut Value) {
    let mut counts = BTreeMap::<String, u64>::new();
    if let Some(creatures) = journal.get("creatures").and_then(Value::as_object) {
        for creature in creatures.values() {
            let Some(references) = creature.get("collections").and_then(Value::as_array) else {
                continue;
            };
            for reference in references {
                if let Some(slug) = reference.get("slug").and_then(Value::as_str) {
                    *counts.entry(slug.to_owned()).or_default() += 1;
                }
            }
        }
    }
    let Some(collections) = journal.get_mut("collections").and_then(Value::as_array_mut) else {
        return;
    };
    for collection in collections {
        let Some(object) = collection.as_object_mut() else {
            continue;
        };
        let slug = object
            .get("slug")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        object.insert(
            "found".into(),
            json!(counts.get(&slug).copied().unwrap_or(0)),
        );
    }
}

pub fn export_backup(store: &mut JournalStore) -> Result<Value, CoreError> {
    store.save()?;
    let mut data = store.snapshot();
    if !data.get("creatures").map(Value::is_object).unwrap_or(false) {
        data.insert("creatures".into(), Value::Object(Map::new()));
    }
    let mut journal = Value::Object(data);
    mark_finds_sent(&mut journal);
    add_collection_progress(&mut journal);
    Ok(journal)
}

pub fn import_backup(store: &mut JournalStore, content: &str) -> Result<usize, CoreError> {
    let journal = read_backup(content)?;
    store.replace_with(journal)?;
    Ok(CreatureStorage::open(store.file.clone()).count())
}
