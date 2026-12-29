use crate::collection::CollectionRef;
use crate::creature_type::{types, CreatureType};
use crate::discovery::{Discovery, DiscoverySyncStatus};
use crate::error::CoreError;
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use chrono::{DateTime, TimeZone, Utc};
use p192::ecdsa::signature::hazmat::PrehashVerifier;
use p192::ecdsa::{Signature, VerifyingKey};
use p192::elliptic_curve::PublicKey;
use p192::pkcs8::DecodePublicKey;
use p192::NistP192;
use serde_json::{json, Map, Value};
use sha2::{Digest, Sha256};

const ALPHABET: &[u8; 64] = b" ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-";
const EVENT_PUBLIC_KEY_PEM: &str = "-----BEGIN PUBLIC KEY-----\nMEkwEwYHKoZIzj0CAQYIKoZIzj0DAQEDMgAESatfNB7KQ1uz4b9yGgng9o4kyLS4\no9z9CjYO2xbAtEBMY2iX8lIq6XvHf/HWbmhO\n-----END PUBLIC KEY-----";
const SIGNATURE_START: usize = 809;
const SIGNATURE_END: usize = 857;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Creature {
    pub event_id: u16,
    pub card_type: u8,
    pub creature_id: u16,
    pub custom_flags: u8,
    pub player_id: u32,
    pub sprite: Vec<u8>,
    pub name_encoded: Vec<u8>,
    pub trait1_encoded: Vec<u8>,
    pub trait2_encoded: Vec<u8>,
    pub trait3_encoded: Vec<u8>,
    pub secret: Vec<u8>,
    pub event_sig: Vec<u8>,
    pub reserved: u8,
    pub found: Vec<Discovery>,
    pub collections: Vec<CollectionRef>,
    pub note: String,
    pub favourite: bool,
    pub favourite_pending: bool,
    pub verified: bool,
}

impl Creature {
    pub fn from_bytes(data: &[u8]) -> Result<Self, CoreError> {
        if data.len() < 858 {
            return Err(CoreError::InvalidLength(data.len()));
        }
        let event_id = u16::from_be_bytes([data[0], data[1]]);
        let creature_id = u16::from_be_bytes([data[3], data[4]]);
        let player_id = ((data[6] as u32) << 16) | ((data[7] as u32) << 8) | data[8] as u32;
        Ok(Self {
            event_id,
            card_type: data[2],
            creature_id,
            custom_flags: data[5],
            player_id,
            sprite: data[9..731].to_vec(),
            name_encoded: data[731..749].to_vec(),
            trait1_encoded: data[749..761].to_vec(),
            trait2_encoded: data[761..773].to_vec(),
            trait3_encoded: data[773..785].to_vec(),
            secret: data[785..809].to_vec(),
            event_sig: data[809..857].to_vec(),
            reserved: data[857],
            found: Vec::new(),
            collections: Vec::new(),
            note: String::new(),
            favourite: false,
            favourite_pending: false,
            verified: false,
        })
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        let mut data = Vec::with_capacity(858);
        data.extend_from_slice(&self.event_id.to_be_bytes());
        data.push(self.card_type);
        data.extend_from_slice(&self.creature_id.to_be_bytes());
        data.push(self.custom_flags);
        data.extend_from_slice(&self.player_id.to_be_bytes()[1..]);
        data.extend_from_slice(&self.sprite);
        data.extend_from_slice(&self.name_encoded);
        data.extend_from_slice(&self.trait1_encoded);
        data.extend_from_slice(&self.trait2_encoded);
        data.extend_from_slice(&self.trait3_encoded);
        data.extend_from_slice(&self.secret);
        data.extend_from_slice(&self.event_sig);
        data.push(self.reserved);
        data
    }

    pub fn card_without_signature(&self) -> Vec<u8> {
        let mut data = self.to_bytes();
        data[SIGNATURE_START..SIGNATURE_END].fill(0);
        data
    }

    fn decode6bit(encoded: &[u8], char_count: usize) -> String {
        let mut chars = String::new();
        let mut bit_buffer = 0u32;
        let mut bits_in_buffer = 0u32;
        for &byte in encoded {
            bit_buffer |= (byte as u32) << bits_in_buffer;
            bits_in_buffer += 8;
            while bits_in_buffer >= 6 && chars.len() < char_count {
                let index = (bit_buffer & 0x3f) as usize;
                bit_buffer >>= 6;
                bits_in_buffer -= 6;
                chars.push(if index < ALPHABET.len() {
                    ALPHABET[index] as char
                } else {
                    '?'
                });
            }
        }
        chars.trim().to_owned()
    }

    pub fn name(&self) -> String {
        Self::decode6bit(&self.name_encoded, 24)
    }

    pub fn trait1(&self) -> String {
        Self::decode6bit(&self.trait1_encoded, 16)
    }

    pub fn trait2(&self) -> String {
        Self::decode6bit(&self.trait2_encoded, 16)
    }

    pub fn trait3(&self) -> String {
        Self::decode6bit(&self.trait3_encoded, 16)
    }

    pub fn secret_str(&self) -> String {
        let end = self
            .secret
            .iter()
            .position(|&byte| byte == 0)
            .unwrap_or(self.secret.len());
        String::from_utf8_lossy(&self.secret[..end])
            .trim()
            .to_owned()
    }

    pub fn event_id_hex(&self) -> String {
        format!("{:04X}", self.event_id)
    }

    pub fn creature_id_hex(&self) -> String {
        format!("{:04X}", self.creature_id)
    }

    pub fn is_valid(&self) -> bool {
        types().by_id(self.card_type).is_some()
    }

    pub fn is_team_card(&self) -> bool {
        self.custom_flags & 0x04 != 0
    }

    pub fn card_type(&self) -> &'static CreatureType {
        types()
            .by_id(self.card_type)
            .unwrap_or_else(|| types().fallback())
    }

    pub fn check_event_sig(&self) -> bool {
        let data = self.to_bytes();
        if data.len() < 49 || self.event_sig.len() != 48 {
            return false;
        }
        let payload = &data[..data.len() - 49];
        let digest = Sha256::digest(payload);
        let Ok(public_key) = PublicKey::<NistP192>::from_public_key_pem(EVENT_PUBLIC_KEY_PEM)
        else {
            return false;
        };
        let key = VerifyingKey::from(public_key);
        let Ok(signature) = Signature::from_slice(&self.event_sig) else {
            return false;
        };
        key.verify_prehash(digest.as_slice(), &signature).is_ok()
    }

    pub fn data_matches(&self, other: &Creature) -> bool {
        let a = self.to_bytes();
        let b = other.to_bytes();
        a[..SIGNATURE_START] == b[..SIGNATURE_START]
    }

    pub fn to_json(&self) -> Value {
        let mut object = Map::new();
        object.insert(
            "card".into(),
            json!(BASE64.encode(self.card_without_signature())),
        );
        object.insert("verified".into(), json!(self.verified));
        object.insert(
            "found".into(),
            Value::Array(self.found.iter().map(Discovery::to_json).collect()),
        );
        if !self.collections.is_empty() {
            object.insert(
                "collections".into(),
                Value::Array(
                    self.collections
                        .iter()
                        .map(CollectionRef::to_json)
                        .collect(),
                ),
            );
        }
        if !self.note.is_empty() {
            object.insert("note".into(), json!(self.note));
        }
        if self.favourite {
            object.insert("favourite".into(), json!(true));
        }
        if self.favourite_pending {
            object.insert("favourite_pending".into(), json!(true));
        }
        Value::Object(object)
    }

    pub fn to_detail_json(&self) -> Value {
        let mut value = self.to_json();
        let object = value.as_object_mut().expect("creature JSON is an object");
        object.insert("creature_id_hex".into(), json!(self.creature_id_hex()));
        object.insert("event_id_hex".into(), json!(self.event_id_hex()));
        object.insert("card_type".into(), json!(self.card_type));
        object.insert("resolved_type_id".into(), json!(self.card_type().id));
        object.insert("name".into(), json!(self.name()));
        object.insert("trait1".into(), json!(self.trait1()));
        object.insert("trait2".into(), json!(self.trait2()));
        object.insert("trait3".into(), json!(self.trait3()));
        object.insert("secret".into(), json!(self.secret_str()));
        object.insert("type".into(), json!(self.card_type().name));
        object.insert("type_icon".into(), json!(self.card_type().icon.clone()));
        object.insert("sprite_data".into(), json!(BASE64.encode(&self.sprite)));
        object.insert("type_color".into(), json!(self.card_type().color.clone()));
        object.insert(
            "text_color".into(),
            json!(self.card_type().text_color.clone()),
        );
        object.insert("palette".into(), json!(self.card_type().palette.clone()));
        object.insert("is_team_card".into(), json!(self.is_team_card()));
        object.insert("is_valid".into(), json!(self.is_valid()));
        value
    }

    pub fn from_json(value: &Value) -> Result<Self, CoreError> {
        let object = value
            .as_object()
            .ok_or_else(|| CoreError::InvalidCard("creature is not an object".into()))?;
        let card = object
            .get("card")
            .and_then(Value::as_str)
            .ok_or_else(|| CoreError::InvalidCard("missing card".into()))?;
        let mut creature = Self::from_bytes(&BASE64.decode(card)?)?;
        creature.verified = match object.get("verified") {
            Some(value) => value.as_bool() == Some(true),
            None => creature.check_event_sig(),
        };
        let fallback = DiscoverySyncStatus::of_old_find(DiscoverySyncStatus::named(
            object.get("sync").and_then(Value::as_str),
        ));
        let discoveries = object
            .get("found")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|entry| Discovery::from_json(entry, fallback))
            .collect();
        creature.found = Discovery::one_per_event(discoveries);
        creature.collections = object
            .get("collections")
            .and_then(Value::as_array)
            .map(|values| CollectionRef::list_from(values))
            .unwrap_or_default();
        creature.note = object
            .get("note")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_owned();
        creature.favourite = object.get("favourite").and_then(Value::as_bool) == Some(true);
        creature.favourite_pending =
            object.get("favourite_pending").and_then(Value::as_bool) == Some(true);
        Ok(creature)
    }

    pub fn from_storage_bytes(data: &[u8]) -> Result<Self, CoreError> {
        if data.len() < 858 {
            return Err(CoreError::InvalidLength(data.len()));
        }
        let mut creature = Self::from_bytes(&data[..858])?;
        creature.verified = creature.check_event_sig();
        if data.len() >= 866 {
            let millis = i64::from_be_bytes(data[858..866].try_into().expect("eight bytes"));
            if millis > 0 {
                if let Some(time) = Utc.timestamp_millis_opt(millis).single() {
                    creature.set_time(Some(time));
                }
            }
        }
        let stored = match data.get(866) {
            Some(0) => Some(DiscoverySyncStatus::Pending),
            Some(1) => Some(DiscoverySyncStatus::Counted),
            Some(2) => Some(DiscoverySyncStatus::Rejected),
            _ => None,
        };
        if let Some(first) = creature.found.first_mut() {
            first.sync_status = DiscoverySyncStatus::of_old_find(stored);
        }
        Ok(creature)
    }

    pub fn last_discovery(&self) -> Option<&Discovery> {
        self.found.last()
    }

    pub fn time(&self) -> Option<DateTime<Utc>> {
        self.last_discovery().map(|discovery| discovery.time)
    }

    pub fn set_time(&mut self, value: Option<DateTime<Utc>>) {
        self.found.clear();
        if let Some(time) = value {
            self.found.push(Discovery::new(time));
        }
    }

    pub fn pending_discovery(&self) -> Option<&Discovery> {
        self.found.iter().find(|discovery| discovery.is_pending())
    }

    fn unfiled_discovery_index(&self) -> Option<usize> {
        self.found.iter().position(|discovery| {
            discovery.event_id.is_none() && discovery.sync_status != DiscoverySyncStatus::Counted
        })
    }

    pub fn note_scan(&mut self, uid: Option<&str>, reads: Option<u32>) -> usize {
        if let Some(index) = self.unfiled_discovery_index() {
            let discovery = &mut self.found[index];
            discovery.sync_status = DiscoverySyncStatus::Pending;
            if uid.is_some() {
                discovery.uid = uid.map(str::to_owned);
            }
            if reads.is_some() {
                discovery.reads = reads;
            }
            index
        } else {
            let mut discovery = Discovery::new(Utc::now());
            discovery.uid = uid.map(str::to_owned);
            discovery.reads = reads;
            self.found.push(discovery);
            self.found.len() - 1
        }
    }

    fn counted_for_index(&self, event_id: Option<&str>, except: usize) -> Option<usize> {
        let mut without_event = None;
        for (index, discovery) in self.found.iter().enumerate() {
            if index == except || !discovery.is_counted() {
                continue;
            }
            let matches = match (&discovery.event_id, event_id) {
                (Some(stored), Some(requested)) => stored == requested,
                (None, None) => true,
                _ => false,
            };
            if matches {
                return Some(index);
            }
            if discovery.event_id.is_none() && without_event.is_none() {
                without_event = Some(index);
            }
        }
        without_event
    }

    pub fn merge_discovery(&mut self, discovery_index: usize, event_id: Option<&str>) {
        if discovery_index >= self.found.len() {
            return;
        }
        let discovery = self.found[discovery_index].clone();
        if let Some(older_index) = self.counted_for_index(event_id, discovery_index) {
            self.found[older_index].absorb(&discovery);
            if self.found[older_index].event_id.is_none() {
                self.found[older_index].set_event_id(event_id);
            }
            self.found.remove(discovery_index);
        } else {
            self.found[discovery_index].count_for(event_id);
        }
    }
}
