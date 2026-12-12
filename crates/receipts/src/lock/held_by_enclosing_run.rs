use std::ffi::OsStr;
use std::path::Path;

use crate::process::{is_ancestor, process_alive};

use super::token_names_holder;

pub(crate) fn held_by_enclosing_run(holder: u32, tmp: &Path, token: Option<&OsStr>) -> bool {
    holder != std::process::id()
        && process_alive(holder)
        && (token_names_holder(holder, tmp, token) || is_ancestor(holder))
}
