#![allow(clippy::missing_safety_doc)]

use crate::altcha::solve_altcha;
use crate::backup::{export_backup, import_backup};
use crate::collection::{CollectionEntry, CollectionRef, CreatureCollection};
use crate::collection_cache::CollectionCache;
use crate::event_cache::EventCache;
use crate::journal::{CreatureStorage, JournalStore};
use crate::ndef::creature_from_ndef;
use crate::{CoreError, Creature};
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde_json::{json, Map, Value};
use std::ffi::{CStr, CString};
use std::os::raw::{c_char, c_int};

fn creature_json(creature: &Creature) -> Value {
    let mut value = creature.to_json();
    let object = value.as_object_mut().expect("creature JSON is an object");
    object.insert("creature_id_hex".into(), json!(creature.creature_id_hex()));
    object.insert("event_id_hex".into(), json!(creature.event_id_hex()));
    object.insert("card_type".into(), json!(creature.card_type));
    object.insert("resolved_type_id".into(), json!(creature.card_type().id));
    object.insert("name".into(), json!(creature.name()));
    object.insert("trait1".into(), json!(creature.trait1()));
    object.insert("trait2".into(), json!(creature.trait2()));
    object.insert("trait3".into(), json!(creature.trait3()));
    object.insert("secret".into(), json!(creature.secret_str()));
    object.insert("type".into(), json!(creature.card_type().name));
    object.insert("sprite_data".into(), json!(BASE64.encode(&creature.sprite)));
    object.insert(
        "type_color".into(),
        json!(creature.card_type().color.clone()),
    );
    object.insert(
        "text_color".into(),
        json!(creature.card_type().text_color.clone()),
    );
    object.insert(
        "palette".into(),
        json!(creature.card_type().palette.clone()),
    );
    object.insert("is_team_card".into(), json!(creature.is_team_card()));
    object.insert("is_valid".into(), json!(creature.is_valid()));
    value
}

fn collection_cache_json(cache: &CollectionCache) -> Value {
    Value::Object(
        cache
            .collections()
            .iter()
            .map(|(slug, collection)| (slug.clone(), collection.to_json()))
            .collect(),
    )
}

fn event_cache_json(cache: &EventCache) -> Value {
    Value::Array(cache.events().iter().map(|event| event.to_json()).collect())
}

fn respond(result: Result<Value, CoreError>) -> *mut c_char {
    let value = match result {
        Ok(result) => json!({"ok": true, "result": result}),
        Err(error) => json!({"ok": false, "error": error.to_string()}),
    };
    CString::new(value.to_string())
        .unwrap_or_else(|_| CString::new("{\"ok\":false,\"error\":\"string error\"}").unwrap())
        .into_raw()
}

unsafe fn text(pointer: *const c_char) -> Result<String, CoreError> {
    if pointer.is_null() {
        return Err(CoreError::InvalidCard("null string".into()));
    }
    Ok(unsafe { CStr::from_ptr(pointer) }
        .to_string_lossy()
        .into_owned())
}

unsafe fn bytes<'a>(pointer: *const u8, length: usize) -> Result<&'a [u8], CoreError> {
    if length == 0 {
        return Ok(&[]);
    }
    if pointer.is_null() {
        return Err(CoreError::InvalidCard("null data".into()));
    }
    Ok(unsafe { std::slice::from_raw_parts(pointer, length) })
}

#[no_mangle]
pub unsafe extern "C" fn cj_free_string(pointer: *mut c_char) {
    if !pointer.is_null() {
        drop(unsafe { CString::from_raw(pointer) });
    }
}

#[no_mangle]
pub unsafe extern "C" fn cj_journal_list(path: *const c_char) -> *mut c_char {
    let result = unsafe { text(path) }.map(|path| {
        let storage = CreatureStorage::open(path);
        Value::Array(
            storage
                .get_all_creatures()
                .into_iter()
                .map(creature_json)
                .collect(),
        )
    });
    respond(result)
}

#[no_mangle]
pub unsafe extern "C" fn cj_journal_add_card(
    path: *const c_char,
    data: *const u8,
    length: usize,
    uid: *const c_char,
    reads: c_int,
) -> *mut c_char {
    let result = (|| {
        let path = unsafe { text(path) }?;
        let data = unsafe { bytes(data, length) }?;
        let uid = if uid.is_null() {
            None
        } else {
            Some(unsafe { text(uid) }?)
        };
        let reads = (reads >= 0).then_some(reads as u32);
        let mut storage = CreatureStorage::open(path);
        let mut creature = Creature::from_bytes(data)?;
        creature.verified = creature.check_event_sig();
        if let Some(existing) = storage.get_creature(&creature.creature_id_hex()).cloned() {
            creature.found.extend(existing.found);
            creature.note = existing.note;
            creature.favourite = existing.favourite;
            creature.favourite_pending = existing.favourite_pending;
        }
        creature.note_scan(uid.as_deref(), reads);
        storage.add_creature(creature.clone())?;
        Ok(creature_json(&creature))
    })();
    respond(result)
}

#[no_mangle]
pub unsafe extern "C" fn cj_journal_remove(path: *const c_char, id: *const c_char) -> *mut c_char {
    let result = (|| {
        let path = unsafe { text(path) }?;
        let id = unsafe { text(id) }?;
        let mut storage = CreatureStorage::open(path);
        storage.remove_creature(&id)?;
        Ok(json!({"removed": true}))
    })();
    respond(result)
}

#[no_mangle]
pub unsafe extern "C" fn cj_journal_set_note(
    path: *const c_char,
    id: *const c_char,
    note: *const c_char,
) -> *mut c_char {
    let result = (|| {
        let path = unsafe { text(path) }?;
        let id = unsafe { text(id) }?;
        let note = unsafe { text(note) }?;
        let mut storage = CreatureStorage::open(path);
        let creature = storage.set_note(&id, &note)?;
        Ok(creature_json(&creature))
    })();
    respond(result)
}

#[no_mangle]
pub unsafe extern "C" fn cj_journal_mark_discovery(
    path: *const c_char,
    id: *const c_char,
    event_id: *const c_char,
    status: *const c_char,
) -> *mut c_char {
    let result = (|| {
        let path = unsafe { text(path) }?;
        let id = unsafe { text(id) }?;
        let event_id = if event_id.is_null() {
            None
        } else {
            Some(unsafe { text(event_id) }?)
        };
        let status = unsafe { text(status) }?;
        let mut storage = CreatureStorage::open(path);
        let mut creature = storage
            .get_creature(&id)
            .cloned()
            .ok_or_else(|| CoreError::InvalidCard("creature not found".into()))?;
        let discovery_index = creature
            .found
            .iter()
            .position(|discovery| discovery.is_pending())
            .ok_or_else(|| CoreError::InvalidCard("no pending discovery".into()))?;
        match status.as_str() {
            "counted" => creature.found[discovery_index].count_for(event_id.as_deref()),
            "merged" => creature.merge_discovery(discovery_index, event_id.as_deref()),
            "rejected" => {
                let discovery = &mut creature.found[discovery_index];
                discovery.set_event_id(event_id.as_deref());
                discovery.sync_status = crate::DiscoverySyncStatus::Rejected;
            }
            _ => return Err(CoreError::InvalidCard("invalid discovery status".into())),
        }
        storage.add_creature(creature.clone())?;
        Ok(creature_json(&creature))
    })();
    respond(result)
}

#[no_mangle]
pub unsafe extern "C" fn cj_card_from_ndef(data: *const u8, length: usize) -> *mut c_char {
    let result = (|| {
        let data = unsafe { bytes(data, length) }?;
        let mut creature = creature_from_ndef(data)?;
        let card = BASE64.encode(creature.to_bytes());
        creature.verified = creature.check_event_sig();
        Ok(json!({"card": card, "creature": creature_json(&creature)}))
    })();
    respond(result)
}

#[no_mangle]
pub unsafe extern "C" fn cj_solve_altcha(challenge: *const c_char) -> *mut c_char {
    let result = (|| {
        let challenge = unsafe { text(challenge) }?;
        let challenge: Value = serde_json::from_str(&challenge)?;
        Ok(Value::String(solve_altcha(&challenge)?))
    })();
    respond(result)
}

#[no_mangle]
pub unsafe extern "C" fn cj_journal_update_collections(
    path: *const c_char,
    update: *const c_char,
) -> *mut c_char {
    let result = (|| {
        let path = unsafe { text(path) }?;
        let update = unsafe { text(update) }?;
        let refs: Vec<Value> = serde_json::from_str(&update)?;
        let mut store = JournalStore::open(path);
        store.merge_collections(&refs);
        store.save()?;
        Ok(Value::Array(store.collections_mut().clone()))
    })();
    respond(result)
}

#[no_mangle]
pub unsafe extern "C" fn cj_journal_set_favourite(
    path: *const c_char,
    id: *const c_char,
    favourite: c_int,
    pending: c_int,
) -> *mut c_char {
    let result = (|| {
        let path = unsafe { text(path) }?;
        let id = unsafe { text(id) }?;
        let mut storage = CreatureStorage::open(path);
        let creature = storage
            .get_creature_mut(&id)
            .ok_or_else(|| CoreError::InvalidCard("creature not found".into()))?;
        creature.favourite = favourite != 0;
        creature.favourite_pending = pending != 0;
        let creature = creature.clone();
        storage.add_creature(creature.clone())?;
        Ok(creature_json(&creature))
    })();
    respond(result)
}

#[no_mangle]
pub unsafe extern "C" fn cj_journal_set_collections(
    path: *const c_char,
    id: *const c_char,
    update: *const c_char,
) -> *mut c_char {
    let result = (|| {
        let path = unsafe { text(path) }?;
        let id = unsafe { text(id) }?;
        let update = unsafe { text(update) }?;
        let refs: Vec<Value> = serde_json::from_str(&update)?;
        let mut storage = CreatureStorage::open(path);
        let creature = storage
            .get_creature_mut(&id)
            .ok_or_else(|| CoreError::InvalidCard("creature not found".into()))?;
        creature.collections = CollectionRef::list_from(&refs);
        let creature = creature.clone();
        storage.add_creature(creature.clone())?;
        Ok(creature_json(&creature))
    })();
    respond(result)
}

#[no_mangle]
pub unsafe extern "C" fn cj_journal_join_team(
    path: *const c_char,
    card: *const c_char,
) -> *mut c_char {
    let result = (|| {
        let path = unsafe { text(path) }?;
        let card = unsafe { text(card) }?;
        let card: Value = serde_json::from_str(&card)?;
        let creature = Creature::from_json(&card)?;
        let mut storage = CreatureStorage::open(path);
        let creature = storage.join_team(creature)?;
        Ok(creature_json(&creature))
    })();
    respond(result)
}

#[no_mangle]
pub unsafe extern "C" fn cj_collection_cache_read(path: *const c_char) -> *mut c_char {
    let result = (|| {
        let path = unsafe { text(path) }?;
        Ok(collection_cache_json(&CollectionCache::open(path)))
    })();
    respond(result)
}

#[no_mangle]
pub unsafe extern "C" fn cj_collection_cache_fetch(
    path: *const c_char,
    update: *const c_char,
) -> *mut c_char {
    let result = (|| {
        let path = unsafe { text(path) }?;
        let update = unsafe { text(update) }?;
        let value: Value = serde_json::from_str(&update)?;
        let collection = CreatureCollection::from_api_json(&value)
            .ok_or_else(|| CoreError::InvalidCard("invalid collection".into()))?;
        let mut cache = CollectionCache::open(path);
        cache.put(collection.clone())?;
        Ok(collection.to_json())
    })();
    respond(result)
}

#[no_mangle]
pub unsafe extern "C" fn cj_journal_in_collection(
    path: *const c_char,
    slug: *const c_char,
) -> *mut c_char {
    let result = (|| {
        let path = unsafe { text(path) }?;
        let slug = unsafe { text(slug) }?;
        let storage = CreatureStorage::open(path);
        Ok(Value::Array(
            storage
                .in_collection(&slug)
                .into_iter()
                .map(creature_json)
                .collect(),
        ))
    })();
    respond(result)
}

#[no_mangle]
pub unsafe extern "C" fn cj_journal_collection_cards(
    path: *const c_char,
    slug: *const c_char,
    update: *const c_char,
) -> *mut c_char {
    let result = (|| {
        let path = unsafe { text(path) }?;
        let slug = unsafe { text(slug) }?;
        let update = unsafe { text(update) }?;
        let downloaded: Vec<Value> = serde_json::from_str(&update)?;
        let entries = downloaded
            .iter()
            .map(CollectionEntry::from_json)
            .collect::<Result<Vec<_>, _>>()?;
        let storage = CreatureStorage::open(path);
        let cards = storage.collection_cards(&slug, &entries);
        Ok(Value::Array(
            cards.iter().map(CollectionEntry::to_json).collect(),
        ))
    })();
    respond(result)
}

#[no_mangle]
pub unsafe extern "C" fn cj_journal_note_collection(
    path: *const c_char,
    update: *const c_char,
) -> *mut c_char {
    let result = (|| {
        let path = unsafe { text(path) }?;
        let update = unsafe { text(update) }?;
        let value: Value = serde_json::from_str(&update)?;
        let collection = CreatureCollection::from_json(&value)?;
        let mut storage = CreatureStorage::open(path);
        let updated = storage.note_collection(&collection)?;
        Ok(json!({"updated": updated}))
    })();
    respond(result)
}

#[no_mangle]
pub unsafe extern "C" fn cj_event_cache_list(path: *const c_char) -> *mut c_char {
    let result = (|| {
        let path = unsafe { text(path) }?;
        Ok(event_cache_json(&EventCache::open(path)))
    })();
    respond(result)
}

#[no_mangle]
pub unsafe extern "C" fn cj_event_cache_get(
    path: *const c_char,
    event_id: *const c_char,
) -> *mut c_char {
    let result = (|| {
        let path = unsafe { text(path) }?;
        let event_id = unsafe { text(event_id) }?;
        let cache = EventCache::open(path);
        Ok(cache
            .get(&event_id)
            .map(|event| event.to_json())
            .unwrap_or(Value::Null))
    })();
    respond(result)
}

#[no_mangle]
pub unsafe extern "C" fn cj_event_cache_event_id_for_find(
    path: *const c_char,
    timestamp: i64,
    event_id: *const c_char,
) -> *mut c_char {
    let result = (|| {
        let path = unsafe { text(path) }?;
        let event_id = if event_id.is_null() {
            None
        } else {
            Some(unsafe { text(event_id) }?)
        };
        let cache = EventCache::open(path);
        Ok(cache
            .event_id_for_find(timestamp, event_id.as_deref())
            .map(Value::String)
            .unwrap_or(Value::Null))
    })();
    respond(result)
}

#[no_mangle]
pub unsafe extern "C" fn cj_event_cache_fetch(
    path: *const c_char,
    update: *const c_char,
) -> *mut c_char {
    let result = (|| {
        let path = unsafe { text(path) }?;
        let update = unsafe { text(update) }?;
        let reply: Value = serde_json::from_str(&update)?;
        let mut cache = EventCache::open(path);
        cache.put(reply)?;
        Ok(cache.raw().clone())
    })();
    respond(result)
}

#[no_mangle]
pub unsafe extern "C" fn cj_event_cache_fill_journal(
    journal_path: *const c_char,
    events_path: *const c_char,
) -> *mut c_char {
    let result = (|| {
        let journal_path = unsafe { text(journal_path) }?;
        let events_path = unsafe { text(events_path) }?;
        let cache = EventCache::open(events_path);
        let mut storage = CreatureStorage::open(journal_path);
        let named = storage.fill_in_events(cache.events())?;
        Ok(json!({"named": named}))
    })();
    respond(result)
}

#[no_mangle]
pub unsafe extern "C" fn cj_journal_export(path: *const c_char) -> *mut c_char {
    let result = (|| {
        let path = unsafe { text(path) }?;
        let mut store = JournalStore::open(path);
        export_backup(&mut store)
    })();
    respond(result)
}

#[no_mangle]
pub unsafe extern "C" fn cj_journal_import(
    path: *const c_char,
    backup: *const c_char,
) -> *mut c_char {
    let result = (|| {
        let path = unsafe { text(path) }?;
        let backup = unsafe { text(backup) }?;
        let mut store = JournalStore::open(path);
        let count = import_backup(&mut store, &backup)?;
        Ok(json!({"count": count}))
    })();
    respond(result)
}

#[no_mangle]
pub unsafe extern "C" fn cj_journal_update_settings(
    path: *const c_char,
    update: *const c_char,
) -> *mut c_char {
    let result = (|| {
        let path = unsafe { text(path) }?;
        let update = unsafe { text(update) }?;
        let fields: Map<String, Value> = serde_json::from_str(&update)?;
        let mut store = JournalStore::open(path);
        Ok(Value::Object(store.update_settings(fields)?))
    })();
    respond(result)
}

#[no_mangle]
pub unsafe extern "C" fn cj_journal_update_player(
    path: *const c_char,
    update: *const c_char,
) -> *mut c_char {
    let result = (|| {
        let path = unsafe { text(path) }?;
        let update = unsafe { text(update) }?;
        let fields: Map<String, Value> = serde_json::from_str(&update)?;
        let mut store = JournalStore::open(path);
        {
            let player = store.player_mut();
            for (key, value) in fields {
                if value.is_null() {
                    player.remove(&key);
                } else {
                    player.insert(key, value);
                }
            }
        }
        store.save()?;
        Ok(Value::Object(store.player_mut().clone()))
    })();
    respond(result)
}
