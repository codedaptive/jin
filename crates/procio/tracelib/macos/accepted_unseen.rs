use std::path::Path;

use crate::config::Config;
use crate::system_folders::SYSTEM;

pub(crate) fn accepted_unseen(config: &Config, program: &Path) -> bool {
    program.parent().is_some_and(|dir| SYSTEM.iter().any(|root| dir == Path::new(root)))
        && program.file_name().is_some_and(|name| {
            config.unseen.as_ref().is_some_and(|names| std::env::split_paths(names).any(|n| n.as_os_str() == name))
        })
}
