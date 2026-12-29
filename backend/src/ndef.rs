use crate::creature::Creature;
use crate::error::CoreError;

pub const MYSTERY_CARD_TYPE: &[u8] = b"mysteryhack.com:cc1";

pub fn creature_from_ndef(data: &[u8]) -> Result<Creature, CoreError> {
    if data.len() < 6 {
        return Err(CoreError::InvalidCard("truncated NDEF record".into()));
    }
    let flags = data[0];
    let type_length = data[1] as usize;
    let (payload_length, mut offset): (usize, usize) = if flags & 0x10 != 0 {
        (data[2] as usize, 3)
    } else {
        (
            u32::from_be_bytes([data[2], data[3], data[4], data[5]]) as usize,
            6,
        )
    };
    let type_start = offset;
    offset = offset
        .checked_add(type_length)
        .ok_or_else(|| CoreError::InvalidCard("NDEF length overflow".into()))?;
    if offset > data.len() {
        return Err(CoreError::InvalidCard("truncated NDEF type".into()));
    }
    let record_type = &data[type_start..offset];
    if flags & 0x08 != 0 {
        if offset >= data.len() {
            return Err(CoreError::InvalidCard("truncated NDEF ID length".into()));
        }
        let id_length = data[offset] as usize;
        offset += 1 + id_length;
    }
    if record_type != MYSTERY_CARD_TYPE {
        return Err(CoreError::InvalidCard("not a Creature Card".into()));
    }
    let end = offset
        .checked_add(payload_length)
        .ok_or_else(|| CoreError::InvalidCard("NDEF length overflow".into()))?;
    if end > data.len() {
        return Err(CoreError::InvalidCard("truncated NDEF payload".into()));
    }
    if payload_length != 858 {
        return Err(CoreError::InvalidCard(format!(
            "expected 858 payload bytes, got {payload_length}"
        )));
    }
    let creature = Creature::from_bytes(&data[offset..end])?;
    if !creature.is_valid() {
        return Err(CoreError::InvalidCard("invalid creature data".into()));
    }
    Ok(creature)
}
