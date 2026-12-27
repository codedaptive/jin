//! jin_trace: Jin's learning tracer for Windows (spec s8, "A learning run"). procio loads this library into the
//! run's program while it is still suspended; it then records each path the process opens, reads, lists or asks
//! about, and loads itself into each process that process starts through a hooked CreateProcess, in a report file
//! per process that procio reads after the run (the format is `Report`'s). It hooks by patching import address tables:
//! every loaded module's but its own, and each module's loaded later (through LdrLoadDll). A cdylib with no crate
//! dependencies, compiled by procio's build.rs with the same rustc for the target, and embedded in procio.
//!
//! No unit tests: every file here runs only inside a Windows process (and the library is built without a test
//! harness); proved by the Windows ZIT crates/procio/tests/trace_windows.rs.

#![deny(unsafe_op_in_unsafe_fn)]

mod create_file_w;
mod create_process_a;
mod create_process_w;
mod exiting;
mod ffi;
mod find_first_file_ex_w;
mod get_file_attributes_ex_w;
mod handle_is_folder;
mod handle_path;
mod hooks;
mod inject;
mod injection;
mod ldr_load_dll;
mod listed_folder;
mod lock_report;
mod nt_create_file;
mod nt_open_file;
mod nt_query_attributes_file;
mod nt_query_directory_file;
mod nt_query_directory_file_ex;
mod nt_query_full_attributes_file;
mod object_path;
mod open_kind;
mod open_report;
mod patch;
mod patch_module;
mod patch_modules;
mod pe;
mod proc_address;
mod record_path;
mod report;
mod report_write;
mod start;
mod start_child;
mod thread_name;
mod traced;
mod tracer;
mod wide_call;
mod wide_cstr;
mod write_record;
mod write_slot;

use core::ffi::c_void;
use std::sync::atomic::Ordering;
use std::sync::OnceLock;

static NAMED_READS: OnceLock<ffi::Proc> = OnceLock::new();

const DLL_PROCESS_DETACH: u32 = 0;
const DLL_PROCESS_ATTACH: u32 = 1;

/// The loader's call. On attach the library starts (`start`); at process exit (detach with `reserved` set) it marks
/// the process as exiting (`EXITING`). It always answers TRUE: a library that refused to load would leave its
/// process unseen for no gain.
#[no_mangle]
#[allow(non_snake_case)]
pub extern "system" fn DllMain(module: *mut c_void, reason: u32, reserved: *mut c_void) -> i32 {
    match reason {
        DLL_PROCESS_ATTACH => start::start(module),
        DLL_PROCESS_DETACH if !reserved.is_null() => exiting::EXITING.store(true, Ordering::Release),
        _ => {}
    }
    1
}
