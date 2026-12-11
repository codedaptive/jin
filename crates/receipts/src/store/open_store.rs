use std::io;
use std::path::Path;

use super::{open_store_mode, ReceiptsMode, Store};

pub fn open_store(repo_root: &Path) -> io::Result<Store> {
    open_store_mode(repo_root, ReceiptsMode::Shared)
}
