use crate::collection::CreatureCollection;
use crate::error::CoreError;
use serde_json::{Map, Value};
use std::collections::BTreeMap;
use std::fs;
use std::io::Write;
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub struct CollectionCache {
    pub file: PathBuf,
    collections: BTreeMap<String, CreatureCollection>,
}

impl CollectionCache {
    pub fn open(file: impl Into<PathBuf>) -> Self {
        let file = file.into();
        let mut cache = Self {
            file,
            collections: BTreeMap::new(),
        };
        let Ok(text) = fs::read_to_string(&cache.file) else {
            return cache;
        };
        let Ok(Value::Object(data)) = serde_json::from_str::<Value>(&text) else {
            return cache;
        };
        for value in data.into_values() {
            if let Ok(mut collection) = CreatureCollection::from_json(&value) {
                collection.slug = collection.slug.to_lowercase();
                cache
                    .collections
                    .insert(collection.slug.clone(), collection);
            }
        }
        cache
    }

    pub fn get(&self, slug: &str) -> Option<&CreatureCollection> {
        self.collections.get(&slug.to_lowercase())
    }

    pub fn collections(&self) -> &BTreeMap<String, CreatureCollection> {
        &self.collections
    }

    pub fn put(&mut self, mut collection: CreatureCollection) -> Result<(), CoreError> {
        collection.slug = collection.slug.to_lowercase();
        self.collections.insert(collection.slug.clone(), collection);
        self.write()
    }

    fn write(&self) -> Result<(), CoreError> {
        let data = self
            .collections
            .iter()
            .map(|(slug, collection)| (slug.clone(), collection.to_json()))
            .collect::<Map<String, Value>>();
        let encoded = serde_json::to_string(&Value::Object(data))?;
        let temporary = PathBuf::from(format!("{}.new", self.file.display()));
        {
            let mut file = fs::File::create(&temporary)?;
            file.write_all(encoded.as_bytes())?;
            file.sync_all()?;
        }
        fs::rename(temporary, &self.file)?;
        Ok(())
    }
}
