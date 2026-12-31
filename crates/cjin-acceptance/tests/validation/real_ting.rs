// codechi:test validation

use super::on_path::on_path;
use std::env;
use std::path::{Path, PathBuf};

pub(super) fn real_ting() -> PathBuf {
    let ting = env::var("CJIN_CCTING").unwrap_or_else(|_| "ccting".into());
    if Path::new(&ting).is_absolute() {
        return ting.into();
    }
    on_path(&ting)
}
