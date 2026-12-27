mod common;

use common::found_time;
use creature_journal_core::{Discovery, DiscoverySyncStatus};
use serde_json::json;

fn counted(event_id: &str, time: chrono::DateTime<chrono::Utc>) -> Discovery {
    let mut discovery = Discovery::new(time);
    discovery.set_event_id(Some(event_id));
    discovery.sync_status = DiscoverySyncStatus::Counted;
    discovery
}

#[test]
fn discovery_json_round_trip() {
    let mut discovery = Discovery::new(found_time());
    discovery.set_event_id(Some("39c3"));
    discovery.uid = Some("04A1B2C3D4E5F6".into());
    discovery.reads = Some(12);
    discovery.sync_status = DiscoverySyncStatus::Counted;
    let restored =
        Discovery::from_json(&discovery.to_json(), DiscoverySyncStatus::Pending).unwrap();
    assert_eq!(restored, discovery);
    assert_eq!(restored.event_id.as_deref(), Some("39C3"));
}

#[test]
fn discovery_json_omits_unknown_values() {
    let discovery = Discovery::new(found_time());
    assert_eq!(
        discovery.to_json(),
        json!({"timestamp": found_time().timestamp_millis(), "sync": "pending"})
    );
}

#[test]
fn invalid_times_are_rejected_and_old_names_are_read() {
    assert!(
        Discovery::from_json(&json!({"sync": "counted"}), DiscoverySyncStatus::Pending).is_none()
    );
    assert!(Discovery::from_json(&json!({"time": 0}), DiscoverySyncStatus::Pending).is_none());
    let restored = Discovery::from_json(
        &json!({"time": found_time().timestamp_millis(), "event": "39c3"}),
        DiscoverySyncStatus::Pending,
    )
    .unwrap();
    assert_eq!(restored.event_id.as_deref(), Some("39C3"));
    assert_eq!(
        DiscoverySyncStatus::named(Some("synced")),
        Some(DiscoverySyncStatus::Counted)
    );
    assert_eq!(DiscoverySyncStatus::named(Some("whatever")), None);
}

#[test]
fn fallback_status_is_used() {
    let restored = Discovery::from_json(
        &json!({"time": found_time().timestamp_millis()}),
        DiscoverySyncStatus::Counted,
    )
    .unwrap();
    assert_eq!(restored.sync_status, DiscoverySyncStatus::Counted);
}

#[test]
fn one_per_event_merges_and_absorbs_metadata() {
    let later = found_time() + chrono::Duration::hours(3);
    let merged =
        Discovery::one_per_event(vec![counted("39c3", later), counted("39C3", found_time())]);
    assert_eq!(merged.len(), 1);
    assert_eq!(merged[0].time, found_time());
    let mut with_uid = counted("39c3", found_time());
    with_uid.uid = Some("04A1".into());
    with_uid.reads = Some(3);
    let merged = Discovery::one_per_event(vec![counted("39c3", found_time()), with_uid]);
    assert_eq!(merged[0].uid.as_deref(), Some("04A1"));
    assert_eq!(merged[0].reads, Some(3));
}

#[test]
fn pending_and_rejected_discoveries_stay_separate() {
    let merged = Discovery::one_per_event(vec![
        Discovery::new(found_time()),
        Discovery {
            sync_status: DiscoverySyncStatus::Rejected,
            ..Discovery::new(found_time())
        },
        Discovery::new(found_time()),
    ]);
    assert_eq!(merged.len(), 2);
    assert_eq!(
        merged.last().unwrap().sync_status,
        DiscoverySyncStatus::Rejected
    );
}
