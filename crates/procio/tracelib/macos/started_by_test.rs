use std::path::Path;

use crate::env_var::env_var;

pub(crate) fn started_by_test() -> bool {
    env_var(c"JIN_SYSTEM_TOOLS").is_some_and(|names| std::env::split_paths(&names).any(|n| n == Path::new("*")))
}
