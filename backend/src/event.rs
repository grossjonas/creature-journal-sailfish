use chrono::{DateTime, Duration, Local, NaiveDate, NaiveDateTime, TimeZone, Utc};
use serde_json::{json, Map, Value};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Event {
    pub id: String,
    pub slug: Option<String>,
    pub name: String,
    pub start_date: Option<DateTime<Utc>>,
    pub end_date: Option<DateTime<Utc>>,
    pub record_from: Option<DateTime<Utc>>,
    pub record_until: Option<DateTime<Utc>>,
    pub is_fallback: bool,
}

impl Event {
    pub fn from_json(value: &Value, fallback: bool) -> Option<Self> {
        let object = value.as_object()?;
        let id = object
            .get("event_id")
            .and_then(value_string)
            .filter(|id| !id.is_empty())?
            .to_uppercase();
        let about = object.get("about").and_then(Value::as_object);
        let slug = object
            .get("slug")
            .and_then(value_string)
            .filter(|slug| !slug.is_empty());
        let name = about
            .and_then(|about| about.get("name"))
            .and_then(value_string)
            .or_else(|| object.get("name").and_then(value_string))
            .unwrap_or_else(|| id.clone());
        let internal_fallback = object
            .get("is_fallback")
            .and_then(Value::as_bool)
            .unwrap_or(false);
        Some(Self {
            id,
            slug,
            name,
            start_date: about
                .and_then(|about| about.get("start_date"))
                .and_then(parse_date),
            end_date: about
                .and_then(|about| about.get("end_date"))
                .and_then(parse_date),
            record_from: object.get("record_from").and_then(parse_date),
            record_until: object.get("record_until").and_then(parse_date),
            is_fallback: fallback || internal_fallback,
        })
    }

    pub fn list_from(value: &Value) -> Vec<Self> {
        let Some(object) = value.as_object() else {
            return Vec::new();
        };
        let mut events = object
            .get("events")
            .and_then(Value::as_array)
            .into_iter()
            .flatten()
            .filter_map(|entry| Self::from_json(entry, false))
            .collect::<Vec<_>>();
        if let Some(fallback) = object
            .get("fallback_event")
            .and_then(|entry| Self::from_json(entry, true))
        {
            events.push(fallback);
        }
        events
    }

    pub fn label(&self) -> &str {
        self.slug.as_deref().unwrap_or(&self.name)
    }

    pub fn covers(&self, time: DateTime<Utc>) -> bool {
        if let (Some(from), Some(until)) = (self.record_from, self.record_until) {
            return time >= from && time < until + Duration::seconds(1);
        }
        if let (Some(start), Some(end)) = (self.start_date, self.end_date) {
            return time >= start && time < end + Duration::days(1);
        }
        false
    }

    pub fn to_json(&self) -> Value {
        let mut object = Map::new();
        object.insert("event_id".into(), json!(self.id));
        object.insert("label".into(), json!(self.label()));
        object.insert("name".into(), json!(self.name));
        object.insert("is_fallback".into(), json!(self.is_fallback));
        if let Some(slug) = &self.slug {
            object.insert("slug".into(), json!(slug));
        }
        if let Some(start) = self.start_date {
            object.insert("start_date".into(), json!(start.to_rfc3339()));
        }
        if let Some(end) = self.end_date {
            object.insert("end_date".into(), json!(end.to_rfc3339()));
        }
        if let Some(from) = self.record_from {
            object.insert("record_from".into(), json!(from.to_rfc3339()));
        }
        if let Some(until) = self.record_until {
            object.insert("record_until".into(), json!(until.to_rfc3339()));
        }
        Value::Object(object)
    }
}

fn value_string(value: &Value) -> Option<String> {
    match value {
        Value::String(value) => Some(value.clone()),
        Value::Number(value) => Some(value.to_string()),
        _ => None,
    }
}

fn parse_date(value: &Value) -> Option<DateTime<Utc>> {
    let text = value.as_str()?;
    if let Ok(date) = DateTime::parse_from_rfc3339(text) {
        return Some(date.with_timezone(&Utc));
    }
    for format in ["%Y-%m-%dT%H:%M:%S%.f", "%Y-%m-%d %H:%M:%S%.f"] {
        if let Ok(date) = NaiveDateTime::parse_from_str(text, format) {
            return Local
                .from_local_datetime(&date)
                .earliest()
                .map(|date| date.with_timezone(&Utc));
        }
    }
    let date = NaiveDate::parse_from_str(text, "%Y-%m-%d").ok()?;
    let date = date.and_hms_opt(0, 0, 0)?;
    Local
        .from_local_datetime(&date)
        .earliest()
        .map(|date| date.with_timezone(&Utc))
}
