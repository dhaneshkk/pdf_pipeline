
# Rust FFI Plugin Pipeline

This project is a demonstration of an extensible, high-performance data processing pipeline in Rust, built using a dynamic plugin architecture. The main application (the `pipeline_runner`) can load and execute processing stages from external dynamic libraries (`.so`, `.dll`, `.dylib`) at runtime without needing to be recompiled.

This pattern is ideal for creating applications where processing logic needs to be added, removed, or updated independently of the core application.

## Key Features

-   **Dynamic Plugin Loading:** New processing stages can be added by simply providing a new shared library file.
-   **Stable FFI Boundary:** A dedicated `pipeline_abi` crate defines a clear, C-compatible "contract" that plugins must adhere to, ensuring stability between the host and plugins.
-   **Safe FFI Handling:** The runner includes safe wrappers for loading libraries and calling plugin functions, handling C string conversions and memory management.
-   **High Performance:** Built in Rust, the pipeline benefits from native speed and memory safety.
-   **Clear Separation of Concerns:** The project is organized into a Cargo workspace, separating the runner, the ABI definition, and the plugins into distinct crates.

## Project Structure

The project is managed as a Cargo workspace with the following structure:

```
.
├── Cargo.toml          # The root workspace manifest
├── pipeline_abi/       # The "contract" crate defining the FFI interface
│   └── src/lib.rs
│   └── Cargo.toml
├── pipeline_runner/    # The main application that loads and runs the plugins
│   └── src/main.rs
│   └── Cargo.toml
└── plugins/            # A directory containing all the plugin crates
    ├── text_to_uppercase/
    │   └── src/lib.rs
    │   └── Cargo.toml
    └── add_json_field/
        └── src/lib.rs
        └── Cargo.toml
```

-   **`pipeline_runner`**: The host application. It takes a list of paths to plugin libraries as command-line arguments, loads them in order, and executes them.
-   **`pipeline_abi`**: Defines the shared data structures and function signatures for communication between the runner and the plugins. **This is the contract.**
-   **`plugins/*`**: Each subdirectory in `plugins/` is an independent Rust crate compiled as a dynamic library (`cdylib`). These are the actual processing stages.

## Prerequisites

You need the Rust toolchain (rustup, rustc, cargo) installed. You can get it from [rustup.rs](https://rustup.rs/).

## Building the Project

The entire workspace, including the runner and all plugins, can be built with a single command from the project's root directory.

For a development build:```bash
cargo build
```

For a production-ready, optimized build:
```bash
cargo build --release
```

The compiled artifacts will be placed in the `target/debug/` or `target/release/` directory.

## Running the Pipeline

To run the pipeline, execute the `pipeline_runner` binary and pass the paths to the compiled plugin libraries as command-line arguments. The stages will be executed in the order they are provided.

#### On Linux or macOS:
```bash
# Using the release build
./target/release/pipeline_runner \
  ./target/release/libtext_to_uppercase.so \
  ./target/release/libadd_json_field.so
```

#### On Windows:
```powershell
# Using the release build
.\target\release\pipeline_runner.exe `
  .\target\release\text_to_uppercase.dll `
  .\target\release\add_json_field.dll
```

### Expected Output

You will see the initial data being passed through each stage and transformed accordingly.

```
--- Loading Pipeline Stages ---
  -> Adding stage: Text to Uppercase
  -> Adding stage: Add JSON Timestamp

--- Running Pipeline ---
Initial data: {"message": "hello world", "source": "input.pdf"}
[Stage 1 - Text to Uppercase]: {"MESSAGE": "HELLO WORLD", "SOURCE": "INPUT.PDF"}
[Stage 2 - Add JSON Timestamp]: {"MESSAGE":"HELLO WORLD","SOURCE":"INPUT.PDF","processed_at":"2025-08-27T08:15:00.123456Z"}
--- Pipeline Finished ---

Final Result: {"MESSAGE":"HELLO WORLD","SOURCE":"INPUT.PDF","processed_at":"2025-08-27T08:15:00.123456Z"}
```

## How to Create a New Plugin

Creating a new processing stage is straightforward.

#### 1. Create a New Library Crate

Use Cargo to create a new library inside the `plugins/` directory.

```bash
cd plugins
cargo new --lib my_new_plugin
```

#### 2. Configure its `Cargo.toml`

Edit `plugins/my_new_plugin/Cargo.toml` to compile it as a dynamic library and add `pipeline_abi` as a dependency.

```toml
[package]
name = "my_new_plugin"
version = "0.1.0"
edition = "2021"

[lib]
crate-type = ["cdylib"] # This is essential for a dynamic library

[dependencies]
# The plugin must depend on the ABI crate to know the function signatures
pipeline_abi = { path = "../../pipeline_abi" }
# Add any other dependencies you need for your logic (e.g., serde_json)
```

#### 3. Implement the Plugin API

Open `plugins/my_new_plugin/src/lib.rs` and implement the four required FFI functions defined in `pipeline_abi`. Use `#[no_mangle]` to prevent the compiler from changing the function names.

Here is a basic template:
```rust
use std::ffi::{CStr, CString};
use std::os::raw::c_char;

/// A helper to safely convert a Rust String to a C-compatible pointer.
/// The caller (the runner) will be responsible for freeing this memory.
fn string_to_c_char_ptr(s: String) -> *mut c_char {
    CString::new(s).unwrap_or_default().into_raw()
}

/// Returns the name of the plugin.
#[no_mangle]
pub unsafe extern "C" fn get_name() -> *mut c_char {
    string_to_c_char_ptr("My New Plugin".to_string())
}

/// Frees the memory allocated for the name.
#[no_mangle]
pub unsafe extern "C" fn free_name(name: *mut c_char) {
    if !name.is_null() {
        let _ = CString::from_raw(name);
    }
}

/// The core processing logic of the plugin.
#[no_mangle]
pub unsafe extern "C" fn process_data(data: *const c_char) -> *mut c_char {
    // 1. Safely convert the C string from the runner into a Rust string.
    if data.is_null() {
        return std::ptr::null_mut();
    }
    let input_str = CStr::from_ptr(data).to_string_lossy().into_owned();

    // 2. Add your processing logic here.
    let processed_str = format!("Plugin processed: {}", input_str);

    // 3. Convert the processed Rust string back to a C-compatible pointer.
    string_to_c_char_ptr(processed_str)
}

/// Frees the memory allocated for the data returned by `process_data`.
/// This prevents memory leaks in the runner.
#[no_mangle]
pub unsafe extern "C" fn free_data(data: *mut c_char) {
    if !data.is_null() {
        let _ = CString::from_raw(data);
    }
}
```

#### 4. Add to Workspace

Finally, add your new plugin crate to the `members` list in the root `Cargo.toml`.

```toml
# In the root Cargo.toml
[workspace]
resolver = "2"
members = [
    "pipeline_abi",
    "pipeline_runner",
    "plugins/text_to_uppercase",
    "plugins/add_json_field",
    "plugins/my_new_plugin", # <-- Add your new plugin here
]
```

Now, when you run `cargo build`, your new plugin will be compiled and ready to be used in the pipeline.

## License

This project is licensed under the MIT License. See the LICENSE file for details.