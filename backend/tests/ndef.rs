mod common;

use common::{card, card_bytes};
use creature_journal_core::creature_from_ndef;

fn ndef_record(payload: &[u8], record_type: &[u8]) -> Vec<u8> {
    let mut data = vec![0xC0, record_type.len() as u8];
    data.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    data.extend_from_slice(record_type);
    data.extend_from_slice(payload);
    data
}

#[test]
fn parses_creature_card_ndef_record() {
    let payload = card();
    let data = ndef_record(&payload, b"mysteryhack.com:cc1");
    let creature = creature_from_ndef(&data).unwrap();
    assert_eq!(creature.name(), "Bill Cyber");
    assert_eq!(creature.creature_id_hex(), "D08C");
    assert_eq!(creature.to_bytes(), payload);
}

#[test]
fn rejects_unknown_creature_types() {
    let mut payload = card_bytes("Unknown", 0xFF, 0xD08C, 0x01, "hello");
    let data = ndef_record(&payload, b"mysteryhack.com:cc1");
    assert!(creature_from_ndef(&data).is_err());
    payload[2] = 0x03;
    let valid = ndef_record(&payload, b"mysteryhack.com:cc1");
    assert!(creature_from_ndef(&valid).is_ok());
}

#[test]
fn rejects_other_or_truncated_records() {
    let payload = card();
    let other = ndef_record(&payload, b"example.com:other");
    assert!(creature_from_ndef(&other).is_err());
    let truncated = ndef_record(&payload, b"mysteryhack.com:cc1");
    assert!(creature_from_ndef(&truncated[..20]).is_err());
}
