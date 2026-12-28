use crate::collection::{CollectionEntry, CollectionRef, CreatureCollection};
use crate::creature::Creature;
use crate::error::CoreError;
use crate::event::Event;
use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use serde_json::{json, Map, Value};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone)]
pub struct JournalStore {
    pub file: PathBuf,
    data: Map<String, Value>,
}

impl JournalStore {
    pub const FILE_NAME: &'static str = "journal.json";
    pub const VERSION: i64 = 6;

    pub fn open(file: impl Into<PathBuf>) -> Self {
        let file = file.into();
        let data = Self::read(&file);
        Self { file, data }
    }

    fn read(file: &Path) -> Map<String, Value> {
        let Ok(text) = fs::read_to_string(file) else {
            return Map::new();
        };
        match serde_json::from_str::<Value>(&text) {
            Ok(Value::Object(data)) => data,
            _ => Map::new(),
        }
    }

    fn section_mut(&mut self, name: &str) -> &mut Map<String, Value> {
        let value = self
            .data
            .entry(name.to_owned())
            .or_insert_with(|| Value::Object(Map::new()));
        if !value.is_object() {
            *value = Value::Object(Map::new());
        }
        value.as_object_mut().expect("section is an object")
    }

    pub fn creatures(&self) -> Option<&Map<String, Value>> {
        self.data.get("creatures").and_then(Value::as_object)
    }

    pub fn creatures_mut(&mut self) -> &mut Map<String, Value> {
        self.section_mut("creatures")
    }

    pub fn player_mut(&mut self) -> &mut Map<String, Value> {
        self.section_mut("player")
    }

    pub fn settings(&self) -> Map<String, Value> {
        self.data
            .get("settings")
            .and_then(Value::as_object)
            .cloned()
            .unwrap_or_default()
    }

    pub fn settings_mut(&mut self) -> &mut Map<String, Value> {
        self.section_mut("settings")
    }

    pub fn update_settings(
        &mut self,
        fields: Map<String, Value>,
    ) -> Result<Map<String, Value>, CoreError> {
        {
            let settings = self.settings_mut();
            for (key, value) in fields {
                if value.is_null() {
                    settings.remove(&key);
                } else {
                    settings.insert(key, value);
                }
            }
        }
        self.save()?;
        Ok(self.settings())
    }

    pub fn collections_mut(&mut self) -> &mut Vec<Value> {
        let value = self
            .data
            .entry("collections".to_owned())
            .or_insert_with(|| Value::Array(Vec::new()));
        if !value.is_array() {
            *value = Value::Array(Vec::new());
        }
        value.as_array_mut().expect("collections is an array")
    }

    pub fn merge_collections(&mut self, refs: &[Value]) {
        let incoming = CollectionRef::list_from(refs);
        if incoming.is_empty() {
            return;
        }
        let mut known = BTreeMap::new();
        for value in self.collections_mut().iter() {
            if let Some(reference) = CollectionRef::from_json(value) {
                known.insert(reference.slug.clone(), reference);
            }
        }
        for reference in incoming {
            known.insert(reference.slug.clone(), reference);
        }
        let mut merged = known.into_values().collect::<Vec<_>>();
        merged.sort_by_key(|reference| reference.name.to_lowercase());
        *self.collections_mut() = merged.iter().map(CollectionRef::to_json).collect();
    }

    pub fn save(&mut self) -> Result<(), CoreError> {
        self.data.insert("version".into(), json!(Self::VERSION));
        let temporary = PathBuf::from(format!("{}.new", self.file.display()));
        let encoded = serde_json::to_string(&Value::Object(self.data.clone()))?;
        {
            let mut file = fs::File::create(&temporary)?;
            use std::io::Write;
            file.write_all(encoded.as_bytes())?;
            file.sync_all()?;
        }
        fs::rename(temporary, &self.file)?;
        Ok(())
    }

    pub fn snapshot(&self) -> Map<String, Value> {
        self.data.clone()
    }

    pub fn replace_with(&mut self, journal: Map<String, Value>) -> Result<(), CoreError> {
        self.data = journal;
        self.save()
    }
}

#[derive(Debug, Clone)]
pub struct CreatureStorage {
    pub store: JournalStore,
    creatures: BTreeMap<String, Creature>,
}

impl CreatureStorage {
    pub fn new(store: JournalStore) -> Self {
        let mut storage = Self {
            store,
            creatures: BTreeMap::new(),
        };
        storage.reload();
        storage
    }

    pub fn open(file: impl Into<PathBuf>) -> Self {
        Self::new(JournalStore::open(file))
    }

    pub fn reload(&mut self) {
        self.creatures.clear();
        let entries = self.store.creatures().cloned().unwrap_or_default();
        for (_, entry) in entries {
            let creature = match entry {
                Value::Object(_) => Creature::from_json(&entry).ok(),
                Value::String(encoded) => BASE64
                    .decode(encoded)
                    .ok()
                    .and_then(|data| Creature::from_storage_bytes(&data).ok()),
                _ => None,
            };
            if let Some(creature) = creature {
                self.creatures.insert(creature.creature_id_hex(), creature);
            }
        }
    }

    pub fn get_creature(&self, id: &str) -> Option<&Creature> {
        self.creatures.get(id)
    }

    pub fn get_creature_mut(&mut self, id: &str) -> Option<&mut Creature> {
        self.creatures.get_mut(id)
    }

    pub fn get_all_creatures(&self) -> Vec<&Creature> {
        let mut creatures = self.creatures.values().collect::<Vec<_>>();
        creatures.sort_by_key(|creature| creature.creature_id);
        creatures
    }

    pub fn in_collection(&self, slug: &str) -> Vec<&Creature> {
        let slug = slug.to_lowercase();
        self.creatures
            .values()
            .filter(|creature| {
                creature
                    .collections
                    .iter()
                    .any(|reference| reference.slug == slug)
            })
            .collect()
    }

    pub fn collection_cards(
        &self,
        slug: &str,
        downloaded: &[CollectionEntry],
    ) -> Vec<CollectionEntry> {
        let mut entries = downloaded.to_vec();
        let mut known = entries
            .iter()
            .map(|entry| entry.creature_id_hex.clone())
            .collect::<BTreeSet<_>>();
        for creature in self.in_collection(slug) {
            if known.insert(creature.creature_id_hex()) {
                entries.push(CollectionEntry::from_creature(
                    creature,
                    entries.len() as i64,
                ));
            }
        }
        entries
    }

    pub fn count(&self) -> usize {
        self.creatures.len()
    }

    pub fn add_creature(&mut self, creature: Creature) -> Result<(), CoreError> {
        self.creatures.insert(creature.creature_id_hex(), creature);
        self.save_changes()
    }

    pub fn remove_creature(&mut self, id: &str) -> Result<(), CoreError> {
        self.creatures.remove(id);
        self.save_changes()
    }

    pub fn set_note(&mut self, id: &str, note: &str) -> Result<Creature, CoreError> {
        let creature = self
            .get_creature_mut(id)
            .ok_or_else(|| CoreError::InvalidCard("creature not found".into()))?;
        creature.note = note.trim().to_owned();
        let creature = creature.clone();
        self.add_creature(creature.clone())?;
        Ok(creature)
    }

    pub fn note_collection(&mut self, cards: &CreatureCollection) -> Result<usize, CoreError> {
        let slug = cards.slug.to_lowercase();
        let mut updated = 0;
        for entry in &cards.entries {
            let Some(creature) = self.creatures.get_mut(&entry.creature_id_hex) else {
                continue;
            };
            if !creature.verified
                || creature
                    .collections
                    .iter()
                    .any(|reference| reference.slug == slug)
            {
                continue;
            }
            creature.collections.push(cards.reference());
            updated += 1;
        }
        if updated > 0 {
            self.save_changes()?;
        }
        Ok(updated)
    }

    pub fn fill_in_events(&mut self, events: &[Event]) -> Result<usize, CoreError> {
        let mut named = 0;
        for creature in self.creatures.values_mut() {
            for discovery in &mut creature.found {
                if discovery.event_id.is_some() || !discovery.is_counted() {
                    continue;
                }
                if let Some(event) = events.iter().find(|event| event.covers(discovery.time)) {
                    discovery.set_event_id(Some(&event.id));
                    named += 1;
                }
            }
        }
        if named > 0 {
            self.save_changes()?;
        }
        Ok(named)
    }

    pub fn join_team(&mut self, mut creature: Creature) -> Result<Creature, CoreError> {
        if let Some(index) = creature
            .found
            .iter()
            .position(|discovery| discovery.is_pending())
        {
            creature.found.remove(index);
        }
        let id = creature.creature_id_hex();
        self.creatures.remove(&id);
        {
            let player = self.store.player_mut();
            player.insert("team_name".into(), json!(creature.name()));
            player.insert("team_id".into(), json!(id));
            player.insert("team_card".into(), creature.to_json());
        }
        self.save_changes()?;
        Ok(creature)
    }

    pub fn save_changes(&mut self) -> Result<(), CoreError> {
        let section = self.store.creatures_mut();
        section.clear();
        for (id, creature) in &self.creatures {
            section.insert(id.clone(), creature.to_json());
        }
        self.store.save()
    }

    pub fn pending_creatures(&self) -> Vec<&Creature> {
        self.creatures
            .values()
            .filter(|creature| {
                creature
                    .found
                    .iter()
                    .any(|discovery| discovery.is_pending())
            })
            .collect()
    }
}
