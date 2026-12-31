use std::path::PathBuf;

use crate::platform::Saved;

pub struct Deny {
    pub(crate) path: PathBuf,
    pub(crate) saved: Option<Saved>,
}
