use crate::patch::Patch;
use crate::{create_file_w::create_file_w, create_process_a::create_process_a, create_process_w::create_process_w};
use crate::{find_first_file_ex_w::find_first_file_ex_w, get_file_attributes_ex_w::get_file_attributes_ex_w};
use crate::{ldr_load_dll::ldr_load_dll, nt_create_file::nt_create_file, nt_open_file::nt_open_file};
use crate::{nt_query_attributes_file::nt_query_attributes_file, nt_query_directory_file::nt_query_directory_file};
use crate::nt_query_directory_file_ex::nt_query_directory_file_ex;
use crate::nt_query_full_attributes_file::nt_query_full_attributes_file;
use crate::nt_set_information_file::nt_set_information_file;

pub fn hooks() -> Vec<Patch> {
    [
        nt_create_file(),
        nt_open_file(),
        nt_set_information_file(),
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
