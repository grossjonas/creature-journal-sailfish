use crate::error::CoreError;
use serde::{Deserialize, Serialize};
use std::sync::OnceLock;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreatureType {
    pub id: u8,
    pub name: String,
    pub icon: String,
    pub color: String,
    #[serde(rename = "textColor")]
    pub text_color: String,
    pub url: Option<String>,
    pub palette: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct CreatureTypes {
    types: Vec<CreatureType>,
}

impl CreatureTypes {
    pub fn load() -> Result<Self, CoreError> {
        Ok(Self {
            types: serde_json::from_str(include_str!("../assets/types.json"))?,
        })
    }

    pub fn all(&self) -> &[CreatureType] {
        &self.types
    }

    pub fn by_id(&self, id: u8) -> Option<&CreatureType> {
        self.types.iter().find(|kind| kind.id == id)
    }

    pub fn by_name(&self, name: &str) -> Option<&CreatureType> {
        self.types.iter().find(|kind| kind.name == name)
    }

    pub fn by_name_or_fallback(&self, name: &str) -> &CreatureType {
        self.by_name(name).unwrap_or_else(|| self.fallback())
    }

    pub fn fallback(&self) -> &CreatureType {
        self.by_name("Default")
            .expect("Default creature type missing")
    }
}

pub fn types() -> &'static CreatureTypes {
    static TYPES: OnceLock<CreatureTypes> = OnceLock::new();
    TYPES.get_or_init(|| CreatureTypes::load().expect("Invalid creature types"))
}
