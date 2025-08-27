use std::ffi::{CStr, CString};
use std::os::raw::c_char;

// Helper to convert a Rust String into a C-compatible pointer
fn string_to_c_char_ptr(s: String) -> *mut c_char {
    CString::new(s).unwrap_or_default().into_raw()
}

#[no_mangle]
pub unsafe extern "C" fn get_name() -> *mut c_char {
    string_to_c_char_ptr("Text to Uppercase".to_string())
}

#[no_mangle]
pub unsafe extern "C" fn free_name(name: *mut c_char) {
    if !name.is_null() {
        // Retake ownership of the CString to deallocate it
        let _ = CString::from_raw(name);
    }
}

#[no_mangle]
pub unsafe extern "C" fn process_data(data: *const c_char) -> *mut c_char {
    if data.is_null() {
        return std::ptr::null_mut();
    }
    let input_str = CStr::from_ptr(data).to_string_lossy().into_owned();
    let processed_str = input_str.to_uppercase();
    string_to_c_char_ptr(processed_str)
}

#[no_mangle]
pub unsafe extern "C" fn free_data(data: *mut c_char) {
    if !data.is_null() {
        let _ = CString::from_raw(data);
    }
}