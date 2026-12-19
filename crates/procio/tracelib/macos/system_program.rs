use std::path::Path;

use crate::system_folders::SYSTEM;

pub(crate) fn system_program(real: &Path) -> bool {
    real == Path::new("/usr/libexec/path_helper") || SYSTEM.iter().any(|dir| real.starts_with(dir))
}
