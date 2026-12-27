mod common;

use common::card;
use creature_journal_core::ffi::{
    cj_card_from_ndef, cj_free_string, cj_journal_add_card, cj_journal_mark_discovery,
};
use serde_json::Value;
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
    }
}
