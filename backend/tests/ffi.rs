mod common;

use common::{card, card_bytes};
use creature_journal_core::ffi::{
    cj_card_from_ndef, cj_creature_detail, cj_event_cache_event_id_for_find, cj_event_cache_fetch,
    cj_event_cache_fill_journal, cj_event_cache_get, cj_event_cache_list, cj_free_string,
    cj_journal_add_card, cj_journal_join_team, cj_journal_mark_discovery,
    cj_journal_set_collections, cj_journal_set_favourite, cj_journal_set_note,
    cj_journal_update_collections,
};
use serde_json::{json, Value};
use std::ffi::{CStr, CString};

unsafe fn response(pointer: *mut std::os::raw::c_char) -> Value {
    let value = CStr::from_ptr(pointer).to_string_lossy().into_owned();
    cj_free_string(pointer);
    serde_json::from_str(&value).unwrap()
}

#[test]
fn ffi_add_list_and_mark_discovery() {
    let directory = tempfile::tempdir().unwrap();
    let path = CString::new(
        directory
            .path()
            .join("journal.json")
            .to_string_lossy()
            .into_owned(),
    )
    .unwrap();
    let id = CString::new("D08C").unwrap();
    let event = CString::new("39C3").unwrap();
    let status = CString::new("counted").unwrap();
    let data = card();
    unsafe {
        let added = response(cj_journal_add_card(
            path.as_ptr(),
            data.as_ptr(),
            data.len(),
            std::ptr::null(),
            -1,
        ));
        assert_eq!(added["ok"], true);
        assert_eq!(added["result"]["creature_id_hex"], "D08C");
        assert_eq!(added["result"]["card_type"], 3);
        assert_eq!(added["result"]["resolved_type_id"], 3);
        let marked = response(cj_journal_mark_discovery(
            path.as_ptr(),
            id.as_ptr(),
            event.as_ptr(),
            status.as_ptr(),
        ));
        assert_eq!(marked["ok"], true);
        assert_eq!(marked["result"]["found"][0]["sync"], "counted");
        assert_eq!(marked["result"]["found"][0]["event_id"], "39C3");
    }
}

#[test]
fn ffi_resolved_type_id_falls_back_for_unknown_cards() {
    let directory = tempfile::tempdir().unwrap();
    let path = CString::new(
        directory
            .path()
            .join("journal.json")
            .to_string_lossy()
            .into_owned(),
    )
    .unwrap();
    let data = card_bytes("Unknown", 0x09, 0xD08D, 0x01, "hello");
    unsafe {
        let added = response(cj_journal_add_card(
            path.as_ptr(),
            data.as_ptr(),
            data.len(),
            std::ptr::null(),
            -1,
        ));
        assert_eq!(added["ok"], true);
        assert_eq!(added["result"]["card_type"], 9);
        assert_eq!(added["result"]["resolved_type_id"], 1);
        assert_eq!(added["result"]["type"], "Default");
    }
}

#[test]
fn ffi_add_card_preserves_tag_uid_and_zero_read_counter() {
    let directory = tempfile::tempdir().unwrap();
    let path = CString::new(
        directory
            .path()
            .join("journal.json")
            .to_string_lossy()
            .into_owned(),
    )
    .unwrap();
    let uid = CString::new("04a1b2c3").unwrap();
    let data = card();
    unsafe {
        let added = response(cj_journal_add_card(
            path.as_ptr(),
            data.as_ptr(),
            data.len(),
            uid.as_ptr(),
            0,
        ));
        assert_eq!(added["ok"], true);
        assert_eq!(added["result"]["found"][0]["uid"], "04a1b2c3");
        assert_eq!(added["result"]["found"][0]["reads"], 0);
    }
    let saved: Value = serde_json::from_str(
        &std::fs::read_to_string(directory.path().join("journal.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(saved["creatures"]["D08C"]["found"][0]["uid"], "04a1b2c3");
    assert_eq!(saved["creatures"]["D08C"]["found"][0]["reads"], 0);
}

#[test]
fn ffi_ndef_returns_raw_card_and_creature() {
    let payload = card();
    let record_type = b"mysteryhack.com:cc1";
    let mut data = vec![0xC0, record_type.len() as u8];
    data.extend_from_slice(&(payload.len() as u32).to_be_bytes());
    data.extend_from_slice(record_type);
    data.extend_from_slice(&payload);
    unsafe {
        let parsed = response(cj_card_from_ndef(data.as_ptr(), data.len()));
        assert_eq!(parsed["ok"], true);
        assert!(!parsed["result"]["card"].as_str().unwrap().is_empty());
        assert_eq!(parsed["result"]["creature"]["name"], "Bill Cyber");
        assert_eq!(parsed["result"]["creature"]["type_color"], "#ffff04");
        assert_eq!(parsed["result"]["creature"]["type_icon"], "bolt");
        assert_eq!(parsed["result"]["creature"]["text_color"], "#000000");
        assert_eq!(
            parsed["result"]["creature"]["palette"]
                .as_array()
                .unwrap()
                .len(),
            16
        );
        assert_eq!(
            parsed["result"]["creature"]["sprite_data"]
                .as_str()
                .unwrap()
                .len(),
            964
        );
    }
}

#[test]
fn ffi_merges_collections_and_persists() {
    let directory = tempfile::tempdir().unwrap();
    let path = CString::new(
        directory
            .path()
            .join("journal.json")
            .to_string_lossy()
            .into_owned(),
    )
    .unwrap();
    let initial = CString::new(
        json!([
            {"slug": "alpha", "name": "Alpha", "amount": 1},
            {"slug": "gamma", "name": "Gamma", "amount": 4}
        ])
        .to_string(),
    )
    .unwrap();
    let update = CString::new(
        json!([
            {"slug": "ALPHA", "name": "Alpha new", "amount": 2},
            {"slug": "beta", "name": "Beta", "amount": 3}
        ])
        .to_string(),
    )
    .unwrap();
    unsafe {
        let first = response(cj_journal_update_collections(
            path.as_ptr(),
            initial.as_ptr(),
        ));
        assert_eq!(first["ok"], true);
        let merged = response(cj_journal_update_collections(
            path.as_ptr(),
            update.as_ptr(),
        ));
        assert_eq!(merged["ok"], true);
        let refs = merged["result"].as_array().unwrap();
        assert_eq!(refs.len(), 3);
        assert_eq!(refs[0]["slug"], "alpha");
        assert_eq!(refs[0]["name"], "Alpha new");
        assert_eq!(refs[0]["amount"], 2);
        assert_eq!(refs[1]["slug"], "beta");
        assert_eq!(refs[2]["slug"], "gamma");
    }
    let saved: Value = serde_json::from_str(
        &std::fs::read_to_string(directory.path().join("journal.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(saved["collections"][0]["name"], "Alpha new");
    assert_eq!(saved["collections"][2]["slug"], "gamma");
}

#[test]
fn ffi_favourite_updates_are_persisted() {
    let directory = tempfile::tempdir().unwrap();
    let path = CString::new(
        directory
            .path()
            .join("journal.json")
            .to_string_lossy()
            .into_owned(),
    )
    .unwrap();
    let id = CString::new("D08C").unwrap();
    let data = card();
    unsafe {
        let added = response(cj_journal_add_card(
            path.as_ptr(),
            data.as_ptr(),
            data.len(),
            std::ptr::null(),
            -1,
        ));
        assert_eq!(added["ok"], true);
        let favourite = response(cj_journal_set_favourite(path.as_ptr(), id.as_ptr(), 1, 1));
        assert_eq!(favourite["ok"], true);
        assert_eq!(favourite["result"]["favourite"], true);
        assert_eq!(favourite["result"]["favourite_pending"], true);
        let cleared = response(cj_journal_set_favourite(path.as_ptr(), id.as_ptr(), 0, 0));
        assert_eq!(cleared["ok"], true);
        assert!(cleared["result"].get("favourite").is_none());
        assert!(cleared["result"].get("favourite_pending").is_none());
    }
    let saved: Value = serde_json::from_str(
        &std::fs::read_to_string(directory.path().join("journal.json")).unwrap(),
    )
    .unwrap();
    assert!(saved["creatures"]["D08C"].get("favourite").is_none());
    assert!(saved["creatures"]["D08C"]
        .get("favourite_pending")
        .is_none());
}

#[test]
fn ffi_note_updates_are_trimmed_and_persisted() {
    let directory = tempfile::tempdir().unwrap();
    let path = CString::new(
        directory
            .path()
            .join("journal.json")
            .to_string_lossy()
            .into_owned(),
    )
    .unwrap();
    let id = CString::new("D08C").unwrap();
    let note = CString::new("  First line\nSecond line  ").unwrap();
    let cleared = CString::new("   ").unwrap();
    let data = card();
    unsafe {
        let added = response(cj_journal_add_card(
            path.as_ptr(),
            data.as_ptr(),
            data.len(),
            std::ptr::null(),
            -1,
        ));
        assert_eq!(added["ok"], true);
        let updated = response(cj_journal_set_note(
            path.as_ptr(),
            id.as_ptr(),
            note.as_ptr(),
        ));
        assert_eq!(updated["ok"], true);
        assert_eq!(updated["result"]["note"], "First line\nSecond line");
        let saved: Value = serde_json::from_str(
            &std::fs::read_to_string(directory.path().join("journal.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(
            saved["creatures"]["D08C"]["note"],
            "First line\nSecond line"
        );
        let cleared_response = response(cj_journal_set_note(
            path.as_ptr(),
            id.as_ptr(),
            cleared.as_ptr(),
        ));
        assert_eq!(cleared_response["ok"], true);
        assert!(cleared_response["result"].get("note").is_none());
        let saved_after_clear: Value = serde_json::from_str(
            &std::fs::read_to_string(directory.path().join("journal.json")).unwrap(),
        )
        .unwrap();
        assert!(saved_after_clear["creatures"]["D08C"].get("note").is_none());
    }
}

#[test]
fn ffi_sets_creature_collections() {
    let directory = tempfile::tempdir().unwrap();
    let path = CString::new(
        directory
            .path()
            .join("journal.json")
            .to_string_lossy()
            .into_owned(),
    )
    .unwrap();
    let id = CString::new("D08C").unwrap();
    let refs =
        CString::new(json!([{"slug": "alpha", "name": "Alpha", "amount": 2}]).to_string()).unwrap();
    let data = card();
    unsafe {
        let added = response(cj_journal_add_card(
            path.as_ptr(),
            data.as_ptr(),
            data.len(),
            std::ptr::null(),
            -1,
        ));
        assert_eq!(added["ok"], true);
        let updated = response(cj_journal_set_collections(
            path.as_ptr(),
            id.as_ptr(),
            refs.as_ptr(),
        ));
        assert_eq!(updated["ok"], true);
        assert_eq!(updated["result"]["collections"][0]["slug"], "alpha");
        assert_eq!(updated["result"]["collections"][0]["amount"], 2);
    }
    let saved: Value = serde_json::from_str(
        &std::fs::read_to_string(directory.path().join("journal.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(
        saved["creatures"]["D08C"]["collections"][0]["name"],
        "Alpha"
    );
}

#[test]
fn ffi_merged_discovery_folds_duplicate_find() {
    let directory = tempfile::tempdir().unwrap();
    let path = CString::new(
        directory
            .path()
            .join("journal.json")
            .to_string_lossy()
            .into_owned(),
    )
    .unwrap();
    let id = CString::new("D08C").unwrap();
    let event = CString::new("39C3").unwrap();
    let counted = CString::new("counted").unwrap();
    let merged_status = CString::new("merged").unwrap();
    let data = card();
    unsafe {
        let added = response(cj_journal_add_card(
            path.as_ptr(),
            data.as_ptr(),
            data.len(),
            std::ptr::null(),
            -1,
        ));
        assert_eq!(added["ok"], true);
        let first = response(cj_journal_mark_discovery(
            path.as_ptr(),
            id.as_ptr(),
            event.as_ptr(),
            counted.as_ptr(),
        ));
        assert_eq!(first["ok"], true);
        let added_again = response(cj_journal_add_card(
            path.as_ptr(),
            data.as_ptr(),
            data.len(),
            std::ptr::null(),
            -1,
        ));
        assert_eq!(added_again["ok"], true);
        assert_eq!(added_again["result"]["found"].as_array().unwrap().len(), 2);
        let merged = response(cj_journal_mark_discovery(
            path.as_ptr(),
            id.as_ptr(),
            event.as_ptr(),
            merged_status.as_ptr(),
        ));
        assert_eq!(merged["ok"], true);
        let found = merged["result"]["found"].as_array().unwrap();
        assert_eq!(found.len(), 1);
        assert_eq!(found[0]["sync"], "counted");
        assert_eq!(found[0]["event_id"], "39C3");
    }
}

#[test]
fn ffi_event_cache_loads_events_and_fills_counted_finds() {
    let directory = tempfile::tempdir().unwrap();
    let journal_path = CString::new(
        directory
            .path()
            .join("journal.json")
            .to_string_lossy()
            .into_owned(),
    )
    .unwrap();
    let events_path = CString::new(
        directory
            .path()
            .join("events.json")
            .to_string_lossy()
            .into_owned(),
    )
    .unwrap();
    let id = CString::new("D08C").unwrap();
    let counted = CString::new("counted").unwrap();
    let reply = CString::new(
        json!({
            "events": [{
                "event_id": "39C3",
                "record_from": "2020-01-01T00:00:00",
                "record_until": "2099-12-31T23:59:59",
                "about": {"name": "Test event"}
            }],
            "fallback_event": {"event_id": "E15E", "name": "Outside an event"}
        })
        .to_string(),
    )
    .unwrap();
    let data = card();
    unsafe {
        let added = response(cj_journal_add_card(
            journal_path.as_ptr(),
            data.as_ptr(),
            data.len(),
            std::ptr::null(),
            -1,
        ));
        assert_eq!(added["ok"], true);
        let marked = response(cj_journal_mark_discovery(
            journal_path.as_ptr(),
            id.as_ptr(),
            std::ptr::null(),
            counted.as_ptr(),
        ));
        assert_eq!(marked["ok"], true);
        assert!(marked["result"]["found"][0].get("event_id").is_none());
        let stored = response(cj_event_cache_fetch(events_path.as_ptr(), reply.as_ptr()));
        assert_eq!(stored["ok"], true);
        let list = response(cj_event_cache_list(events_path.as_ptr()));
        assert_eq!(list["ok"], true);
        assert!(list["result"].as_array().unwrap().len() >= 2);
        let event_id = CString::new("39c3").unwrap();
        let event = response(cj_event_cache_get(events_path.as_ptr(), event_id.as_ptr()));
        assert_eq!(event["result"]["event_id"], "39C3");
        assert_eq!(event["result"]["label"], "Test event");
        let timestamp = response(cj_event_cache_event_id_for_find(
            events_path.as_ptr(),
            1789652819000,
            std::ptr::null(),
        ));
        assert_eq!(timestamp["result"], "39C3");
        let fallback = response(cj_event_cache_event_id_for_find(
            events_path.as_ptr(),
            0,
            std::ptr::null(),
        ));
        assert_eq!(fallback["result"], "E15E");
        let filled = response(cj_event_cache_fill_journal(
            journal_path.as_ptr(),
            events_path.as_ptr(),
        ));
        assert_eq!(filled["result"]["named"], 1);
        let filled_again = response(cj_event_cache_fill_journal(
            journal_path.as_ptr(),
            events_path.as_ptr(),
        ));
        assert_eq!(filled_again["result"]["named"], 0);
    }
    let saved: Value = serde_json::from_str(
        &std::fs::read_to_string(directory.path().join("journal.json")).unwrap(),
    )
    .unwrap();
    assert_eq!(saved["creatures"]["D08C"]["found"][0]["event_id"], "39C3");
}

#[test]
fn ffi_join_team_removes_pending_and_allows_missing_entry() {
    let directory = tempfile::tempdir().unwrap();
    let path = CString::new(
        directory
            .path()
            .join("journal.json")
            .to_string_lossy()
            .into_owned(),
    )
    .unwrap();
    let data = card_bytes("Bill Cyber", 0x03, 0xD08C, 0x05, "hello");
    unsafe {
        let added = response(cj_journal_add_card(
            path.as_ptr(),
            data.as_ptr(),
            data.len(),
            std::ptr::null(),
            -1,
        ));
        assert_eq!(added["ok"], true);
        assert_eq!(added["result"]["is_team_card"], true);
        let card = CString::new(added["result"].to_string()).unwrap();
        let joined = response(cj_journal_join_team(path.as_ptr(), card.as_ptr()));
        assert_eq!(joined["ok"], true);
        assert_eq!(joined["result"]["found"].as_array().unwrap().len(), 0);
        let saved: Value = serde_json::from_str(
            &std::fs::read_to_string(directory.path().join("journal.json")).unwrap(),
        )
        .unwrap();
        assert!(saved["creatures"].get("D08C").is_none());
        assert_eq!(saved["player"]["team_id"], "D08C");
        assert_eq!(saved["player"]["team_name"], "Bill Cyber");
        assert!(saved["player"]["team_card"].get("name").is_none());
        let team_card = CString::new(saved["player"]["team_card"].to_string()).unwrap();
        let details = response(cj_creature_detail(team_card.as_ptr()));
        assert_eq!(details["ok"], true);
        assert_eq!(details["result"]["name"], "Bill Cyber");
        assert_eq!(details["result"]["type_icon"], "bolt");
        assert!(!details["result"]["sprite_data"]
            .as_str()
            .unwrap()
            .is_empty());
        assert_eq!(
            saved["player"]["team_card"]["found"]
                .as_array()
                .unwrap()
                .len(),
            0
        );
        let joined_again = response(cj_journal_join_team(path.as_ptr(), card.as_ptr()));
        assert_eq!(joined_again["ok"], true);
    }
}
