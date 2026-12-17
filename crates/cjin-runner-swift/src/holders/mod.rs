mod load;
#[cfg(test)]
mod load_tests;
mod save;

pub(crate) use load::load;
pub(crate) use save::save;
use std::path::{Path, PathBuf};

fn path(state: &Path, root: &str) -> PathBuf {
    let name = if root.is_empty() { "_top".to_string() } else { root.replace('/', "%") };
    state.join("swift").join("holders").join(format!("{name}.json"))
}
