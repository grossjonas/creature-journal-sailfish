use base64::{engine::general_purpose::STANDARD as BASE64, Engine as _};
use creature_journal_core::ffi::cj_journal_update_player;
use creature_journal_core::solve_altcha;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::ffi::{CStr, CString};

fn challenge() -> Value {
    json!({
        "algorithm": "SHA-256",
        "challenge": hex::encode(Sha256::digest(b"salt42")),
        "salt": "salt",
        "maxnumber": 100,
        "signature": "signature"
    })
}

#[test]
fn solves_altcha_challenge() {
    let solution = solve_altcha(&challenge()).unwrap();
    let decoded: Value =
        serde_json::from_str(&String::from_utf8(BASE64.decode(solution).unwrap()).unwrap())
            .unwrap();
    assert_eq!(decoded["number"], 42);
    assert_eq!(decoded["salt"], "salt");
    assert_eq!(decoded["algorithm"], "SHA-256");
    assert_eq!(decoded["signature"], "signature");
}

#[test]
fn rejects_unknown_algorithm_and_unsolved_challenge() {
    let mut unknown = challenge();
    unknown["algorithm"] = json!("MD5");
    assert!(solve_altcha(&unknown).is_err());
    let mut unsolved = challenge();
    unsolved["maxnumber"] = json!(1);
    assert!(solve_altcha(&unsolved).is_err());
}

unsafe fn response(pointer: *mut std::os::raw::c_char) -> Value {
    let value = CStr::from_ptr(pointer).to_string_lossy().into_owned();
    creature_journal_core::ffi::cj_free_string(pointer);
    serde_json::from_str(&value).unwrap()
}

#[test]
fn ffi_updates_player_section() {
    let directory = tempfile::tempdir().unwrap();
    let path = CString::new(
        directory
            .path()
            .join("journal.json")
            .to_string_lossy()
            .into_owned(),
    )
    .unwrap();
    let update = CString::new(
        json!({"player_id": "ABC123", "key": "test-key", "username": "Tester"}).to_string(),
    )
    .unwrap();
    unsafe {
        let result = response(cj_journal_update_player(path.as_ptr(), update.as_ptr()));
        assert_eq!(result["ok"], true);
        assert_eq!(result["result"]["player_id"], "ABC123");
        assert_eq!(result["result"]["username"], "Tester");
        let saved: Value = serde_json::from_str(
            &std::fs::read_to_string(directory.path().join("journal.json")).unwrap(),
        )
        .unwrap();
        assert_eq!(saved["player"]["player_id"], "ABC123");
        assert_eq!(saved["player"]["key"], "test-key");
    }
}

#[test]
fn ffi_removes_null_player_fields() {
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
        json!({
            "player_id": "ABC123",
            "key": "test-key",
            "username": "Tester",
            "event_id": "39C3",
            "team_name": "Team"
        })
        .to_string(),
    )
    .unwrap();
    let update = CString::new(json!({"username": null, "event_id": null}).to_string()).unwrap();
    unsafe {
        let initial_result = response(cj_journal_update_player(path.as_ptr(), initial.as_ptr()));
        assert_eq!(initial_result["ok"], true);
        let updated = response(cj_journal_update_player(path.as_ptr(), update.as_ptr()));
        assert_eq!(updated["ok"], true);
        assert!(updated["result"].get("username").is_none());
        assert!(updated["result"].get("event_id").is_none());
        assert_eq!(updated["result"]["team_name"], "Team");
    }
    let saved: Value = serde_json::from_str(
        &std::fs::read_to_string(directory.path().join("journal.json")).unwrap(),
    )
    .unwrap();
    assert!(saved["player"].get("username").is_none());
    assert!(saved["player"].get("event_id").is_none());
    assert_eq!(saved["player"]["team_name"], "Team");
}
