use std::fs;
use std::path::Path;

use crate::deny::Deny;
use crate::did_not_take::DidNotTake;
use crate::finish::finish;
use crate::kind::Kind;
use crate::platform;
use crate::refused::refused;
use crate::took::Took;

impl Deny {
    pub fn file(path: &Path) -> Result<Deny, DidNotTake> {
        let saved = platform::deny(path, Kind::File).map_err(|s| refused(path, Took::SetFailed(s)))?;
        finish(path, saved, Took::from_probes([fs::File::open(path).map(drop)]))
    }
}
