use std::path::Path;

use crate::env_var::env_var;
use crate::system_program::system_program;
use crate::under_protected_folder::under_protected_folder;

pub(crate) fn in_place(path: &Path, real: &Path) -> bool {
    system_program(real)
        && under_protected_folder(path)
        && env_var(c"JIN_SYSTEM_TOOLS")
            .is_some_and(|names| std::env::split_paths(&names).any(|n| Some(n.as_os_str()) == path.file_name()))
}
