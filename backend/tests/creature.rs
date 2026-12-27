mod common;

use common::{card, card_bytes, found_time, old_storage_bytes};
use creature_journal_core::{Creature, DiscoverySyncStatus};
use serde_json::json;

#[test]
fn reads_every_field_from_its_fixed_position() {
    let creature = Creature::from_bytes(&card()).unwrap();
    assert_eq!(creature.event_id_hex(), "39C3");
    assert_eq!(creature.card_type().name, "CYBER");
    assert_eq!(creature.creature_id_hex(), "D08C");
    assert_eq!(creature.custom_flags, 1);
    assert_eq!(creature.player_id, 0x123456);
    assert_eq!(creature.sprite.len(), 722);
    assert_eq!(creature.sprite[1], 1);
    assert!(creature.event_sig.iter().all(|&byte| byte == 0xAB));
}

#[test]
fn detects_team_cards() {
    assert!(!Creature::from_bytes(&card()).unwrap().is_team_card());
    assert!(
        Creature::from_bytes(&card_bytes("Bill Cyber", 0x03, 0xD08C, 0x04, "hello"))
            .unwrap()
            .is_team_card()
    );
    assert!(
        Creature::from_bytes(&card_bytes("Bill Cyber", 0x03, 0xD08C, 0x07, "hello"))
            .unwrap()
            .is_team_card()
    );
}

#[test]
fn decodes_names_traits_and_secret() {
    let creature = Creature::from_bytes(&card()).unwrap();
    assert_eq!(creature.name(), "Bill Cyber");
    assert_eq!(creature.trait1(), "Top Hat");
    assert_eq!(creature.trait2(), "Triangular");
    assert_eq!(creature.trait3(), "Cyber Fire");
    assert_eq!(creature.secret_str(), "hello");
}

#[test]
fn decodes_full_length_name() {
    let name = "ABCDEFGHIJKLMNOPQRSTUVWX";
    let creature = Creature::from_bytes(&card_bytes(name, 0x03, 0xD08C, 0x01, "hello")).unwrap();
    assert_eq!(creature.name(), name);
}

#[test]
fn rejects_short_data_and_unknown_types() {
    assert!(Creature::from_bytes(&vec![0; 857]).is_err());
    assert!(Creature::from_bytes(&card()).unwrap().is_valid());
    assert!(
        !Creature::from_bytes(&card_bytes("Bill Cyber", 0x09, 0xD08C, 0x01, "hello"))
            .unwrap()
            .is_valid()
    );
}

#[test]
fn bytes_round_trip_and_data_match_ignores_signature() {
    let bytes = card();
    let creature = Creature::from_bytes(&bytes).unwrap();
    assert_eq!(creature.to_bytes(), bytes);
    let mut other_bytes = bytes.clone();
    other_bytes[809..857].fill(0);
    let other = Creature::from_bytes(&other_bytes).unwrap();
    assert!(creature.data_matches(&other));
    let different =
        Creature::from_bytes(&card_bytes("Bill Cypher", 0x03, 0xD08C, 0x01, "hello")).unwrap();
    assert!(!creature.data_matches(&different));
}

#[test]
fn stored_creature_drops_signature_but_keeps_verification() {
    let mut creature = Creature::from_bytes(&card()).unwrap();
    creature.verified = true;
    let stored = creature.to_json();
    let restored = Creature::from_json(&stored).unwrap();
    assert_eq!(restored.name(), "Bill Cyber");
    assert_eq!(restored.secret_str(), "hello");
    assert!(restored.event_sig.iter().all(|&byte| byte == 0));
    assert!(restored.verified);
    let mut without_verification = stored.clone();
    without_verification
        .as_object_mut()
        .unwrap()
        .remove("verified");
    assert!(!Creature::from_json(&without_verification).unwrap().verified);
}

#[test]
fn invalid_signatures_fail_verification() {
    let mut bytes = card();
    bytes[809..857].fill(0);
    assert!(!Creature::from_bytes(&bytes).unwrap().check_event_sig());
    assert!(!Creature::from_bytes(&card()).unwrap().check_event_sig());
}

#[test]
fn reads_old_storage_bytes() {
    let mut creature = Creature::from_bytes(&card()).unwrap();
    creature.set_time(Some(found_time()));
    creature.found[0].sync_status = DiscoverySyncStatus::Counted;
    let restored = Creature::from_storage_bytes(&old_storage_bytes(&creature)).unwrap();
    assert_eq!(restored.name(), "Bill Cyber");
    assert_eq!(restored.time(), Some(found_time()));
    assert_eq!(restored.found[0].sync_status, DiscoverySyncStatus::Counted);
    assert!(restored.found[0].event_id.is_none());
}

#[test]
fn note_scan_joins_or_retries_unfiled_discoveries() {
    let mut creature = Creature::from_bytes(&card()).unwrap();
    let first = creature.note_scan(Some("04A1"), None);
    assert!(creature.found[first].is_pending());
    let again = creature.note_scan(None, Some(5));
    assert_eq!(first, again);
    assert_eq!(creature.found.len(), 1);
    assert_eq!(creature.found[first].uid.as_deref(), Some("04A1"));
    assert_eq!(creature.found[first].reads, Some(5));
    creature.found[first].sync_status = DiscoverySyncStatus::Rejected;
    assert_eq!(creature.note_scan(None, None), first);
    assert!(creature.found[first].is_pending());
    creature.found[first].count_for(Some("39c3"));
    let second = creature.note_scan(None, None);
    assert_ne!(first, second);
    assert_eq!(creature.found.len(), 2);
}

#[test]
fn merge_discovery_keeps_one_per_event() {
    let mut creature = Creature::from_bytes(&card()).unwrap();
    let first = creature.note_scan(None, None);
    creature.found[first].count_for(Some("39c3"));
    let second = creature.note_scan(None, None);
    creature.merge_discovery(second, Some("39C3"));
    assert_eq!(creature.found.len(), 1);
    assert_eq!(creature.found[0].event_id.as_deref(), Some("39C3"));
}

#[test]
fn json_ignores_unknown_fields() {
    let mut creature = Creature::from_bytes(&card()).unwrap();
    creature.set_time(Some(found_time()));
    let mut stored = creature.to_json();
    stored["shiny"] = json!(true);
    stored["found"][0]["traded"] = json!(true);
    let restored = Creature::from_json(&stored).unwrap();
    assert_eq!(restored.time(), Some(found_time()));
}
