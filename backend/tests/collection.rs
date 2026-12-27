use creature_journal_core::{CollectionRef, CreatureCollection};
use serde_json::json;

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
fn collection_local_json_round_trip() {
    let collection = CreatureCollection::from_api_json(&collection_body()).unwrap();
    let restored = CreatureCollection::from_json(&collection.to_json()).unwrap();
    assert_eq!(restored.slug, collection.slug);
    assert_eq!(restored.name, collection.name);
    assert_eq!(restored.amount, collection.amount);
    assert_eq!(restored.icon_creature_id, collection.icon_creature_id);
    assert_eq!(restored.entries, collection.entries);
}
