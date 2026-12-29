mod common;

use common::card_bytes;
use creature_journal_core::collection_cache::CollectionCache;
use creature_journal_core::journal::CreatureStorage;
use creature_journal_core::{CollectionRef, Creature, CreatureCollection};
use serde_json::{json, Value};

#[test]
fn collection_refs_accept_objects_and_bare_slugs() {
    let refs = CollectionRef::list_from(&[
        json!({"slug": "Bill8", "name": "8 Shades of Bill", "amount": 8}),
        json!("FOREST"),
        json!(""),
        json!(null),
        json!({"name": "no slug"}),
    ]);
    assert_eq!(refs.len(), 2);
    assert_eq!(refs[0].slug, "bill8");
    assert_eq!(refs[0].name, "8 Shades of Bill");
    assert_eq!(refs[0].amount, 8);
    assert_eq!(refs[1].slug, "forest");
    assert_eq!(refs[1].amount, 0);
}

fn collection_body() -> serde_json::Value {
    json!({
        "collection": {
            "name": "8 Shades of Bill",
            "slug": "bill8",
            "description": "A Bill creature of every type.",
            "artist": "Swali from MysteryHack",
            "amount": 2,
            "icon_id": "D08C"
        },
        "creatures": [
            {
                "event_id": "39C3",
                "creature_type": "CYBER",
                "creature_id": "D08C",
                "sprite_data": "MzMz",
                "name": "Bill Cyber",
                "trait1": "Top Hat",
                "trait2": "Triangular",
                "trait3": "Cyber Fire",
                "collection_position": 1
            },
            {
                "event_id": "39C3",
                "creature_type": "Daemon",
                "creature_id": "5CF9",
                "sprite_data": "MxMz",
                "name": "Angry Bill",
                "trait1": "Stare Contest",
                "trait2": "Daemonic Aura",
                "trait3": "Angry Fire",
                "collection_position": 0
            }
        ]
    })
}

#[test]
fn collection_api_json_is_parsed_and_sorted() {
    let collection = CreatureCollection::from_api_json(&collection_body()).unwrap();
    assert_eq!(collection.slug, "bill8");
    assert_eq!(collection.name, "8 Shades of Bill");
    assert_eq!(collection.artist.as_deref(), Some("Swali from MysteryHack"));
    assert_eq!(collection.amount, 2);
    assert_eq!(collection.entries.len(), 2);
    assert_eq!(collection.icon_creature_id.as_deref(), Some("D08C"));
    assert_eq!(collection.entries[0].creature_id_hex, "5CF9");
    assert_eq!(collection.entries[1].creature_id_hex, "D08C");
    assert_eq!(
        collection.entries[1].traits,
        ["Top Hat", "Triangular", "Cyber Fire"]
    );
    assert_eq!(collection.entries[1].event_id_hex.as_deref(), Some("39C3"));
}

#[test]
fn collection_entry_json_contains_rendering_data() {
    let collection = CreatureCollection::from_api_json(&collection_body()).unwrap();
    let entry = collection
        .entries
        .iter()
        .find(|entry| entry.creature_id_hex == "D08C")
        .unwrap();
    let value = entry.to_json();
    assert_eq!(value["type_color"], "#ffff04");
    assert_eq!(value["type_icon"], "bolt");
    assert_eq!(value["type_id"], 3);
    assert_eq!(value["text_color"], "#000000");
    assert_eq!(value["palette"].as_array().unwrap().len(), 16);
    assert_eq!(value["sprite_data"], "MzMz");
}

#[test]
fn collection_local_json_round_trip() {
    let collection = CreatureCollection::from_api_json(&collection_body()).unwrap();
    let restored = CreatureCollection::from_json(&collection.to_json()).unwrap();
    assert_eq!(restored.slug, collection.slug);
    assert_eq!(restored.name, collection.name);
    assert_eq!(restored.amount, collection.amount);
    assert_eq!(restored.icon_creature_id, collection.icon_creature_id);
    assert_eq!(restored.entries, collection.entries);
}

#[test]
fn collection_cache_persists_and_skips_invalid_collections() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("collections.json");
    let collection = CreatureCollection::from_api_json(&collection_body()).unwrap();
    let mut cache = CollectionCache::open(&path);
    cache.put(collection.clone()).unwrap();

    let restored = CollectionCache::open(&path);
    assert_eq!(restored.get("BILL8").unwrap().entries, collection.entries);
    let saved: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert!(saved["bill8"]["entries"].is_array());

    std::fs::write(
        &path,
        json!({"bill8": {"slug": "bill8", "entries": [{"creature_id": "D08C"}]}}).to_string(),
    )
    .unwrap();
    let restored = CollectionCache::open(&path);
    assert!(restored.get("bill8").is_none());
}

#[test]
fn storage_merges_and_notes_collection_cards() {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("journal.json");
    let mut storage = CreatureStorage::open(&path);
    let mut verified =
        Creature::from_bytes(&card_bytes("Bill Cyber", 0x03, 0xD08C, 0x01, "hello")).unwrap();
    verified.verified = true;
    storage.add_creature(verified).unwrap();
    let unverified =
        Creature::from_bytes(&card_bytes("Angry Bill", 0x03, 0x5CF9, 0x01, "hello")).unwrap();
    storage.add_creature(unverified).unwrap();

    let collection = CreatureCollection::from_api_json(&collection_body()).unwrap();
    assert_eq!(storage.note_collection(&collection).unwrap(), 1);
    assert_eq!(storage.in_collection("bill8").len(), 1);
    assert_eq!(
        storage.get_creature("D08C").unwrap().collections[0].slug,
        "bill8"
    );
    assert!(storage.get_creature("5CF9").unwrap().collections.is_empty());

    let mut downloaded = collection.entries.clone();
    downloaded.retain(|entry| entry.creature_id_hex != "D08C");
    let cards = storage.collection_cards("bill8", &downloaded);
    assert_eq!(cards.len(), 2);
    assert_eq!(cards.last().unwrap().creature_id_hex, "D08C");
}
