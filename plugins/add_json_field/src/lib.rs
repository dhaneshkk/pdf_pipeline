use std::ffi::{CStr, CString};
use std::os::raw::c_char;
use chrono::Utc;
use serde_json::{json, Value};

fn string_to_c_char_ptr(s: String) -> *mut c_char {
    CString::new(s).unwrap_or_default().into_raw()
}

#[no_mangle]
pub unsafe extern "C" fn get_name() -> *mut c_char {
    string_to_c_char_ptr("Add JSON Timestamp".to_string())
}

#[no_mangle]
pub unsafe extern "C" fn free_name(name: *mut c_char) {
    if !name.is_null() { let _ = CString::from_raw(name); }
}

#[no_mangle]
pub unsafe extern "C" fn process_data(data: *const c_char) -> *mut c_char {
    if data.is_null() { return std::ptr::null_mut(); }
    let input_str = CStr::from_ptr(data).to_string_lossy();

    let mut json_value: Value = serde_json::from_str(&input_str)
        .unwrap_or_else(|_| json!({ "original_data": input_str }));

    if let Some(obj) = json_value.as_object_mut() {
        obj.insert("processed_at".to_string(), json!(Utc::now().to_rfc3339()));
    }

    let processed_str = serde_json::to_string(&json_value).unwrap_or_default();
    string_to_c_char_ptr(processed_str)
}

#[no_mangle]
pub unsafe extern "C" fn free_data(data: *mut c_char) {
    if !data.is_null() { let _ = CString::from_raw(data); }
}