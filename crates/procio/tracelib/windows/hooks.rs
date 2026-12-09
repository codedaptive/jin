//! `hooks`: every patch the library installs. No unit tests: the library runs only inside a Windows process; proved
//! by the Windows ZIT crates/procio/tests/trace_windows.rs.

use crate::patch::Patch;
use crate::{create_file_w::create_file_w, create_process_a::create_process_a, create_process_w::create_process_w};
use crate::{find_first_file_ex_w::find_first_file_ex_w, get_file_attributes_ex_w::get_file_attributes_ex_w};
use crate::{ldr_load_dll::ldr_load_dll, nt_create_file::nt_create_file, nt_open_file::nt_open_file};
use crate::{nt_query_attributes_file::nt_query_attributes_file, nt_query_directory_file::nt_query_directory_file};
use crate::nt_query_directory_file_ex::nt_query_directory_file_ex;
use crate::nt_query_full_attributes_file::nt_query_full_attributes_file;

/// Each hook whose original this system has; one it lacks is not installed. Called once, before any patching.
pub fn hooks() -> Vec<Patch> {
    [
        nt_create_file(),
        nt_open_file(),
        nt_query_attributes_file(),
        nt_query_full_attributes_file(),
        nt_query_directory_file(),
        nt_query_directory_file_ex(),
        ldr_load_dll(),
        create_file_w(),
        get_file_attributes_ex_w(),
        find_first_file_ex_w(),
        create_process_w(),
        create_process_a(),
    ]
    .into_iter()
    .flatten()
    .collect()
}
