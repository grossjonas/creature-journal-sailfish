use chrono::{DateTime, TimeZone, Utc};
use serde::{Deserialize, Serialize};
use serde_json::{json, Map, Value};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DiscoverySyncStatus {
    Pending,
    Counted,
    Rejected,
}

impl DiscoverySyncStatus {
    pub fn name(self) -> &'static str {
        match self {
            Self::Pending => "pending",
            Self::Counted => "counted",
            Self::Rejected => "rejected",
        }
    }

    pub fn named(value: Option<&str>) -> Option<Self> {
        match value {
            Some("synced") => Some(Self::Counted),
            Some("pending") => Some(Self::Pending),
            Some("counted") => Some(Self::Counted),
            Some("rejected") => Some(Self::Rejected),
            _ => None,
        }
    }

    pub fn of_old_find(stored: Option<Self>) -> Self {
        match stored {
            Some(Self::Rejected) => Self::Rejected,
            _ => Self::Counted,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Discovery {
    pub event_id: Option<String>,
    pub time: DateTime<Utc>,
    pub uid: Option<String>,
    pub reads: Option<u32>,
    pub sync_status: DiscoverySyncStatus,
    pub reporting: bool,
}

impl Discovery {
    pub fn new(time: DateTime<Utc>) -> Self {
        Self {
            event_id: None,
            time,
            uid: None,
            reads: None,
            sync_status: DiscoverySyncStatus::Pending,
            reporting: false,
        }
    }

    pub fn set_event_id(&mut self, value: Option<&str>) {
        self.event_id = value.map(str::to_uppercase);
    }

    pub fn is_pending(&self) -> bool {
        self.sync_status == DiscoverySyncStatus::Pending && !self.reporting
    }

    pub fn is_counted(&self) -> bool {
        self.sync_status == DiscoverySyncStatus::Counted
    }

    pub fn count_for(&mut self, event_id: Option<&str>) {
        self.set_event_id(event_id);
        self.sync_status = DiscoverySyncStatus::Counted;
    }

    pub fn absorb(&mut self, other: &Discovery) {
        if other.time < self.time {
            self.time = other.time;
        }
        if self.uid.is_none() {
            self.uid = other.uid.clone();
        }
        if self.reads.is_none() {
            self.reads = other.reads;
        }
    }

    pub fn to_json(&self) -> Value {
        let mut object = Map::new();
        object.insert("timestamp".into(), json!(self.time.timestamp_millis()));
        if let Some(event_id) = &self.event_id {
            object.insert("event_id".into(), json!(event_id));
        }
        if let Some(uid) = &self.uid {
            object.insert("uid".into(), json!(uid));
        }
        if let Some(reads) = self.reads {
            object.insert("reads".into(), json!(reads));
        }
        object.insert("sync".into(), json!(self.sync_status.name()));
        Value::Object(object)
    }

    pub fn from_json(value: &Value, fallback: DiscoverySyncStatus) -> Option<Self> {
        let object = value.as_object()?;
        let millis = object
            .get("timestamp")
            .or_else(|| object.get("time"))
            .and_then(Value::as_i64)?;
        if millis <= 0 {
            return None;
        }
        let time = Utc.timestamp_millis_opt(millis).single()?;
        let event_id = object
            .get("event_id")
            .or_else(|| object.get("event"))
            .and_then(Value::as_str)
            .map(str::to_uppercase);
        let uid = object.get("uid").and_then(Value::as_str).map(str::to_owned);
        let reads = object
            .get("reads")
            .and_then(Value::as_u64)
            .and_then(|value| u32::try_from(value).ok());
        let sync_status = object
            .get("sync")
            .and_then(Value::as_str)
            .and_then(|value| DiscoverySyncStatus::named(Some(value)))
            .unwrap_or(fallback);
        Some(Self {
            event_id,
            time,
            uid,
            reads,
            sync_status,
            reporting: false,
        })
    }

    pub fn one_per_event(discoveries: Vec<Discovery>) -> Vec<Discovery> {
        let mut result: Vec<Discovery> = Vec::new();
        let mut indices: HashMap<String, usize> = HashMap::new();
        for discovery in discoveries {
            let key = discovery
                .event_id
                .clone()
                .unwrap_or_else(|| format!("no event, {}", discovery.sync_status.name()));
            if let Some(&index) = indices.get(&key) {
                result[index].absorb(&discovery);
            } else {
                indices.insert(key, result.len());
                result.push(discovery);
            }
        }
        result
    }
}
