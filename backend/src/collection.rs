use crate::creature::Creature;
use crate::creature_type::types;
use crate::error::CoreError;
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde_json::{json, Map, Value};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollectionEntry {
    pub creature_id_hex: String,
    pub name: String,
    pub type_name: String,
    pub sprite_base64: String,
    pub position: i64,
    pub traits: Vec<String>,
    pub event_id_hex: Option<String>,
}

impl CollectionEntry {
    pub fn sprite(&self) -> Result<Vec<u8>, CoreError> {
        Ok(BASE64.decode(&self.sprite_base64)?)
    }

    pub fn from_creature(creature: &Creature, position: i64) -> Self {
        Self {
            creature_id_hex: creature.creature_id_hex(),
            name: creature.name(),
            type_name: creature.card_type().name.clone(),
            sprite_base64: BASE64.encode(&creature.sprite),
            position,
            traits: vec![creature.trait1(), creature.trait2(), creature.trait3()],
            event_id_hex: creature.verified.then(|| creature.event_id_hex()),
        }
    }

    pub fn from_api_json(value: &Value, fallback_position: i64) -> Option<Self> {
        let object = value.as_object()?;
        let id = object.get("creature_id")?.as_str()?;
        let sprite = object.get("sprite_data")?.as_str()?;
        if id.is_empty() || sprite.is_empty() {
            return None;
        }
        let traits = ["trait1", "trait2", "trait3"]
            .into_iter()
            .map(|key| {
                object
                    .get(key)
                    .and_then(Value::as_str)
                    .unwrap_or_default()
                    .to_owned()
            })
            .collect();
        Some(Self {
            creature_id_hex: id.to_uppercase(),
            name: object
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            type_name: object
                .get("creature_type")
                .and_then(Value::as_str)
                .unwrap_or("Default")
                .to_owned(),
            sprite_base64: sprite.to_owned(),
            position: object
                .get("collection_position")
                .and_then(Value::as_i64)
                .unwrap_or(fallback_position),
            traits,
            event_id_hex: object
                .get("event_id")
                .and_then(Value::as_str)
                .map(str::to_uppercase),
        })
    }

    pub fn to_json(&self) -> Value {
        let mut object = Map::new();
        object.insert("creature_id".into(), json!(self.creature_id_hex));
        object.insert("name".into(), json!(self.name));
        object.insert("creature_type".into(), json!(self.type_name));
        object.insert("sprite_data".into(), json!(self.sprite_base64));
        object.insert(
            "type_color".into(),
            json!(self.creature_type().color.clone()),
        );
        object.insert("type_icon".into(), json!(self.creature_type().icon.clone()));
        object.insert("type_id".into(), json!(self.creature_type().id));
        object.insert(
            "text_color".into(),
            json!(self.creature_type().text_color.clone()),
        );
        object.insert(
            "palette".into(),
            json!(self.creature_type().palette.clone()),
        );
        object.insert("position".into(), json!(self.position));
        object.insert("traits".into(), json!(self.traits));
        if let Some(event_id) = &self.event_id_hex {
            object.insert("event_id".into(), json!(event_id));
        }
        Value::Object(object)
    }

    pub fn from_json(value: &Value) -> Result<Self, CoreError> {
        let object = value
            .as_object()
            .ok_or_else(|| CoreError::InvalidCard("collection entry is not an object".into()))?;
        let creature_id_hex = object
            .get("creature_id")
            .and_then(Value::as_str)
            .ok_or_else(|| CoreError::InvalidCard("missing creature_id".into()))?
            .to_owned();
        let sprite_base64 = object
            .get("sprite_data")
            .and_then(Value::as_str)
            .ok_or_else(|| CoreError::InvalidCard("missing sprite_data".into()))?
            .to_owned();
        let traits = object
            .get("traits")
            .and_then(Value::as_array)
            .ok_or_else(|| CoreError::InvalidCard("missing traits".into()))?
            .iter()
            .map(|value| {
                value
                    .as_str()
                    .map(str::to_owned)
                    .ok_or_else(|| CoreError::InvalidCard("invalid trait".into()))
            })
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            creature_id_hex,
            name: object
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_owned(),
            type_name: object
                .get("creature_type")
                .and_then(Value::as_str)
                .unwrap_or("Default")
                .to_owned(),
            sprite_base64,
            position: object.get("position").and_then(Value::as_i64).unwrap_or(0),
            traits,
            event_id_hex: object
                .get("event_id")
                .and_then(Value::as_str)
                .map(str::to_owned),
        })
    }

    pub fn creature_type(&self) -> &crate::creature_type::CreatureType {
        types().by_name_or_fallback(&self.type_name)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CreatureCollection {
    pub slug: String,
    pub name: String,
    pub description: Option<String>,
    pub artist: Option<String>,
    pub amount: usize,
    pub entries: Vec<CollectionEntry>,
    pub icon_creature_id: Option<String>,
}

impl CreatureCollection {
    pub fn from_api_json(value: &Value) -> Option<Self> {
        let root = value.as_object()?;
        let collection = root.get("collection")?.as_object()?;
        let slug = collection.get("slug")?.as_str()?;
        if slug.is_empty() {
            return None;
        }
        let mut entries = root
            .get("creatures")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .enumerate()
            .filter_map(|(index, entry)| CollectionEntry::from_api_json(entry, index as i64))
            .collect::<Vec<_>>();
        entries.sort_by_key(|entry| entry.position);
        let icon_creature_id = collection
            .get("icon_id")
            .and_then(Value::as_str)
            .filter(|id| !id.is_empty())
            .map(str::to_uppercase);
        let amount = collection
            .get("amount")
            .and_then(Value::as_u64)
            .and_then(|value| usize::try_from(value).ok())
            .unwrap_or(entries.len());
        Some(Self {
            slug: slug.to_lowercase(),
            name: collection
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or(slug)
                .to_owned(),
            description: collection
                .get("description")
                .and_then(Value::as_str)
                .map(str::to_owned),
            artist: collection
                .get("artist")
                .and_then(Value::as_str)
                .map(str::to_owned),
            amount,
            entries,
            icon_creature_id,
        })
    }

    pub fn reference(&self) -> CollectionRef {
        CollectionRef {
            slug: self.slug.clone(),
            name: self.name.clone(),
            amount: self.amount as u32,
        }
    }

    pub fn to_json(&self) -> Value {
        let mut object = Map::new();
        object.insert("slug".into(), json!(self.slug));
        object.insert("name".into(), json!(self.name));
        if let Some(description) = &self.description {
            object.insert("description".into(), json!(description));
        }
        if let Some(artist) = &self.artist {
            object.insert("artist".into(), json!(artist));
        }
        object.insert("amount".into(), json!(self.amount));
        object.insert(
            "entries".into(),
            Value::Array(self.entries.iter().map(CollectionEntry::to_json).collect()),
        );
        if let Some(icon) = &self.icon_creature_id {
            object.insert("icon_id".into(), json!(icon));
        }
        Value::Object(object)
    }

    pub fn from_json(value: &Value) -> Result<Self, CoreError> {
        let object = value
            .as_object()
            .ok_or_else(|| CoreError::InvalidCard("collection is not an object".into()))?;
        let slug = object
            .get("slug")
            .and_then(Value::as_str)
            .ok_or_else(|| CoreError::InvalidCard("missing collection slug".into()))?
            .to_owned();
        let mut entries = object
            .get("entries")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .map(CollectionEntry::from_json)
            .collect::<Result<Vec<_>, _>>()?;
        entries.sort_by_key(|entry| entry.position);
        let amount = object
            .get("amount")
            .and_then(Value::as_u64)
            .and_then(|value| usize::try_from(value).ok())
            .unwrap_or(entries.len());
        Ok(Self {
            slug: slug.clone(),
            name: object
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or(&slug)
                .to_owned(),
            description: object
                .get("description")
                .and_then(Value::as_str)
                .map(str::to_owned),
            artist: object
                .get("artist")
                .and_then(Value::as_str)
                .map(str::to_owned),
            amount,
            entries,
            icon_creature_id: object
                .get("icon_id")
                .and_then(Value::as_str)
                .map(str::to_owned),
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CollectionRef {
    pub slug: String,
    pub name: String,
    pub amount: u32,
}

impl CollectionRef {
    pub fn from_json(value: &Value) -> Option<Self> {
        if let Some(slug) = value.as_str() {
            let slug = slug.trim();
            if slug.is_empty() {
                return None;
            }
            return Some(Self {
                slug: slug.to_lowercase(),
                name: slug.to_owned(),
                amount: 0,
            });
        }
        let object = value.as_object()?;
        let slug = object.get("slug")?.as_str()?;
        if slug.is_empty() {
            return None;
        }
        Some(Self {
            slug: slug.to_lowercase(),
            name: object
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or(slug)
                .to_owned(),
            amount: object
                .get("amount")
                .and_then(Value::as_u64)
                .and_then(|value| u32::try_from(value).ok())
                .unwrap_or(0),
        })
    }

    pub fn list_from(values: &[Value]) -> Vec<Self> {
        values.iter().filter_map(Self::from_json).collect()
    }

    pub fn to_json(&self) -> Value {
        json!({
            "slug": self.slug,
            "name": self.name,
            "amount": self.amount,
        })
    }
}
