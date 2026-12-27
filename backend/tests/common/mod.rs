#![allow(dead_code)]

use chrono::{DateTime, TimeZone, Utc};
use creature_journal_core::{Creature, DiscoverySyncStatus};

pub const ALPHABET: &[u8; 64] = b" ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-";

pub fn encode6bit(text: &str, byte_count: usize) -> Vec<u8> {
    let mut out = vec![0u8; byte_count];
    for (index, character) in text.bytes().enumerate() {
        let value = ALPHABET
            .iter()
            .position(|&candidate| candidate == character)
            .unwrap() as u32;
        for bit in 0..6 {
            if value & (1 << bit) == 0 {
                continue;
            }
            let position = index * 6 + bit;
            out[position / 8] |= 1 << (position % 8);
        }
    }
    out
}

pub fn card_bytes(
    name: &str,
    card_type: u8,
    creature_id: u16,
    custom_flags: u8,
    secret: &str,
) -> Vec<u8> {
    let mut data = Vec::new();
    data.extend_from_slice(&[0x39, 0xC3]);
    data.push(card_type);
    data.extend_from_slice(&creature_id.to_be_bytes());
    data.push(custom_flags);
    data.extend_from_slice(&[0x12, 0x34, 0x56]);
    data.extend((0..722).map(|index| (index % 256) as u8));
    data.extend_from_slice(&encode6bit(name, 18));
    data.extend_from_slice(&encode6bit("Top Hat", 12));
    data.extend_from_slice(&encode6bit("Triangular", 12));
    data.extend_from_slice(&encode6bit("Cyber Fire", 12));
    let mut secret_bytes = vec![0u8; 24];
    secret_bytes[..secret.len()].copy_from_slice(secret.as_bytes());
    data.extend_from_slice(&secret_bytes);
    data.extend_from_slice(&[0xAB; 48]);
    data.push(0);
    assert_eq!(data.len(), 858);
    data
}

pub fn card() -> Vec<u8> {
    card_bytes("Bill Cyber", 0x03, 0xD08C, 0x01, "hello")
}

pub fn old_storage_bytes(creature: &Creature) -> Vec<u8> {
    let mut data = creature.to_bytes();
    let millis = creature
        .time()
        .map(|time| time.timestamp_millis())
        .unwrap_or(0);
    data.extend_from_slice(&millis.to_be_bytes());
    let status = creature
        .last_discovery()
        .map(|discovery| discovery.sync_status)
        .unwrap_or(DiscoverySyncStatus::Pending);
    data.push(match status {
        DiscoverySyncStatus::Pending => 0,
        DiscoverySyncStatus::Counted => 1,
        DiscoverySyncStatus::Rejected => 2,
    });
    data
}

pub fn found_time() -> DateTime<Utc> {
    Utc.timestamp_millis_opt(1789652819000).single().unwrap()
}
