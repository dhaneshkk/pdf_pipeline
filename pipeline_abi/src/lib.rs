use std::os::raw::c_char;

/// The core function that every plugin must implement.
/// It takes a C string as input and must return a C string as output.
/// The returned string must be allocated by the plugin and its memory
/// managed via the `free_data` function.
pub type ProcessDataFunc = unsafe extern "C" fn(data: *const c_char) -> *mut c_char;

/// A function to free the memory allocated by the plugin for the returned data.
pub type FreeDataFunc = unsafe extern "C" fn(data: *mut c_char);

/// A function that returns the name of the plugin.
/// The name must also be freed using `free_name`.
pub type GetNameFunc = unsafe extern "C" fn() -> *mut c_char;
pub type FreeNameFunc = unsafe extern "C" fn(name: *mut c_char);

/// A struct to hold the functions loaded from a plugin.
/// This is a convenience for the runner.
pub struct PluginApi {
    pub get_name: GetNameFunc,
    pub free_name: FreeNameFunc,
    pub process_data: ProcessDataFunc,
    pub free_data: FreeDataFunc,
}