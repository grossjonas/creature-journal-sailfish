use crate::error::CoreError;
use crate::event::Event;
use chrono::{TimeZone, Utc};
use serde_json::Value;
use std::fs;
use std::io::Write;
use std::path::PathBuf;

const PACKAGED_EVENTS: &str = include_str!("../../assets/events.json");

#[derive(Debug, Clone)]
pub struct EventCache {
    pub file: PathBuf,
    raw: Value,
    events: Vec<Event>,
    packaged: Vec<Event>,
}

impl EventCache {
    pub fn open(file: impl Into<PathBuf>) -> Self {
        let packaged_raw: Value = serde_json::from_str(PACKAGED_EVENTS).unwrap_or(Value::Null);
        let packaged = Event::list_from(&packaged_raw);
        let mut cache = Self {
            file: file.into(),
            raw: packaged_raw,
            events: packaged.clone(),
            packaged,
        };
        if let Ok(text) = fs::read_to_string(&cache.file) {
            if let Ok(raw) = serde_json::from_str::<Value>(&text) {
                let downloaded = Event::list_from(&raw);
                if !downloaded.is_empty() {
                    cache.raw = raw;
                    cache.events = downloaded;
                }
            }
        }
        cache.merge_packaged_windows();
        cache
    }

    pub fn events(&self) -> &[Event] {
        &self.events
    }

    pub fn raw(&self) -> &Value {
        &self.raw
    }

    pub fn get(&self, event_id: &str) -> Option<&Event> {
        let event_id = event_id.to_uppercase();
        self.events.iter().find(|event| event.id == event_id)
    }

    pub fn at(&self, time: chrono::DateTime<Utc>) -> Option<&Event> {
        self.events.iter().find(|event| event.covers(time))
    }

    pub fn event_id_for_find(&self, timestamp: i64, event_id: Option<&str>) -> Option<String> {
        let time = Utc.timestamp_millis_opt(timestamp).single()?;
        if let Some(event) = self.at(time) {
            return Some(event.id.clone());
        }
        if let Some(event_id) = event_id {
            return Some(event_id.to_uppercase());
        }
        self.events
            .iter()
            .find(|event| event.is_fallback)
            .or_else(|| self.packaged.iter().find(|event| event.is_fallback))
            .map(|event| event.id.clone())
    }

    pub fn put(&mut self, reply: Value) -> Result<(), CoreError> {
        if !reply.is_object() {
            return Err(CoreError::InvalidEvent(
                "expected an event response object".into(),
            ));
        }
        self.events = Event::list_from(&reply);
        self.raw = reply;
        self.merge_packaged_windows();
        self.write()
    }

    fn merge_packaged_windows(&mut self) {
        for event in &mut self.events {
            let packaged = self
                .packaged
                .iter()
                .find(|packaged| packaged.id == event.id)
                .cloned();
            if let Some(packaged) = packaged {
                if event.record_from.is_none() {
                    event.record_from = packaged.record_from;
                }
                if event.record_until.is_none() {
                    event.record_until = packaged.record_until;
                }
            }
        }
    }

    fn write(&self) -> Result<(), CoreError> {
        let encoded = serde_json::to_string(self.raw())?;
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

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn temporary_file(name: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("creature-journal-{name}-{nonce}.json"))
    }

    #[test]
    fn packaged_events_include_fallback_and_record_windows() {
        let cache = EventCache::open(temporary_file("packaged"));
        assert!(cache.get("39C3").is_some());
        assert!(cache.get("39c3").is_some());
        assert!(cache.events().iter().any(|event| event.is_fallback));
        let event = cache.get("39C3").unwrap();
        assert!(event.record_from.is_some());
        assert!(event.record_until.is_some());
    }

    #[test]
    fn downloaded_events_inherit_packaged_record_window() {
        let file = temporary_file("window");
        let reply = json!({
            "events": [{"event_id": "39c3", "slug": "test", "about": {"name": "Test"}}],
            "fallback_event": {"event_id": "E15E", "name": "Outside an event"}
        });
        let mut cache = EventCache::open(&file);
        cache.put(reply).unwrap();
        let event = cache.get("39C3").unwrap();
        assert_eq!(event.slug.as_deref(), Some("test"));
        assert!(event.record_from.is_some());
        assert!(event.record_until.is_some());
        let reopened = EventCache::open(&file);
        assert!(reopened.get("39C3").unwrap().record_from.is_some());
        let _ = fs::remove_file(file);
    }

    #[test]
    fn event_dates_cover_the_whole_end_day() {
        let event = Event::from_json(
            &json!({
                "event_id": "39C3",
                "about": {"start_date": "2026-09-17", "end_date": "2026-09-20"}
            }),
            false,
        )
        .unwrap();
        let start = event.start_date.unwrap();
        let end = event.end_date.unwrap();
        assert!(event.covers(start));
        assert!(event.covers(end + chrono::Duration::days(1) - chrono::Duration::milliseconds(1)));
        assert!(!event.covers(start - chrono::Duration::milliseconds(1)));
        assert!(!event.covers(end + chrono::Duration::days(1)));
    }

    #[test]
    fn event_id_for_find_uses_covering_event_then_fallback() {
        let file = temporary_file("lookup");
        let mut cache = EventCache::open(&file);
        cache
            .put(json!({
                "events": [{
                    "event_id": "39C3",
                    "record_from": "2026-09-15T00:00:00",
                    "record_until": "2026-09-21T23:59:59",
                    "about": {"name": "Test event"}
                }],
                "fallback_event": {"event_id": "E15E", "name": "Outside an event"}
            }))
            .unwrap();
        let timestamp = 1789652819000;
        assert_eq!(
            cache.event_id_for_find(timestamp, None).as_deref(),
            Some("39C3")
        );
        assert_eq!(cache.event_id_for_find(0, None).as_deref(), Some("E15E"));
        assert_eq!(
            cache.event_id_for_find(0, Some("ab12")).as_deref(),
            Some("AB12")
        );
        assert_eq!(cache.event_id_for_find(0, Some("")).as_deref(), Some(""));
        let _ = fs::remove_file(file);
    }
}
