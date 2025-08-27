use anyhow::{Context, Result};
use libloading::{Library, Symbol};
use pipeline_abi::*;
use std::env;
use std::ffi::{CStr, CString};

/// A safe wrapper around a loaded plugin library.
struct PipelineStage {
    name: String,
    api: PluginApi,
    // The library must be kept alive for the symbols to be valid.
    _library: Library,
}

impl PipelineStage {
    /// Load a plugin from a dynamic library file.
    pub unsafe fn new(path: &str) -> Result<Self> {
        let library = Library::new(path)
            .with_context(|| format!("Failed to load library: {}", path))?;

        // Load all the required functions from the library
        let get_name: Symbol<GetNameFunc> = library.get(b"get_name\0")?;
        let free_name: Symbol<FreeNameFunc> = library.get(b"free_name\0")?;
        let process_data: Symbol<ProcessDataFunc> = library.get(b"process_data\0")?;
        let free_data: Symbol<FreeDataFunc> = library.get(b"free_data\0")?;

        let name_ptr = get_name();
        let name = CStr::from_ptr(name_ptr).to_string_lossy().into_owned();
        free_name(name_ptr);

        let api = PluginApi {
            get_name: *get_name.into_raw(),
            free_name: *free_name.into_raw(),
            process_data: *process_data.into_raw(),
            free_data: *free_data.into_raw(),
        };

        Ok(Self {
            name,
            api,
            _library: library,
        })
    }

    /// Process data through this stage, handling the FFI conversions.
    pub fn process(&self, input: &str) -> Result<String> {
        let input_cstr = CString::new(input)?;

        // Unsafe block to call C functions
        let output_ptr = unsafe {
            (self.api.process_data)(input_cstr.as_ptr())
        };

        if output_ptr.is_null() {
            return Err(anyhow::anyhow!("Plugin '{}' returned a null pointer.", self.name));
        }

        let output = unsafe {
            let output_cstr = CStr::from_ptr(output_ptr);
            let output_str = output_cstr.to_string_lossy().into_owned();
            // IMPORTANT: Free the memory that the plugin allocated.
            (self.api.free_data)(output_ptr);
            output_str
        };

        Ok(output)
    }
}

/// Represents the entire pipeline of stages.
struct Pipeline {
    stages: Vec<PipelineStage>,
}

impl Pipeline {
    pub fn new() -> Self {
        Self { stages: vec![] }
    }

    pub fn add_stage(&mut self, stage: PipelineStage) {
        println!("  -> Adding stage: {}", stage.name);
        self.stages.push(stage);
    }

    pub fn run(&self, initial_data: &str) -> Result<String> {
        println!("\n--- Running Pipeline ---");
        println!("Initial data: {}", initial_data);

        let mut current_data = initial_data.to_string();

        for (i, stage) in self.stages.iter().enumerate() {
            current_data = stage.process(&current_data)?;
            println!("[Stage {} - {}]: {}", i + 1, stage.name, current_data);
        }

        println!("--- Pipeline Finished ---\n");
        Ok(current_data)
    }
}

fn main() -> Result<()> {
    let args: Vec<String> = env::args().collect();
    if args.len() < 2 {
        eprintln!("Usage: {} <path_to_plugin1.so> <path_to_plugin2.so> ...", args[0]);
        return Ok(());
    }

    let mut pipeline = Pipeline::new();
    println!("--- Loading Pipeline Stages ---");
    for path in &args[1..] {
        // We must use an unsafe block here because loading and using
        // dynamic libraries is inherently unsafe.
        let stage = unsafe { PipelineStage::new(path)? };
        pipeline.add_stage(stage);
    }

    // Example initial data
    let initial_json = r#"{"message": "hello world", "source": "input.pdf"}"#;

    let final_result = pipeline.run(initial_json)?;

    println!("Final Result: {}", final_result);

    Ok(())
}