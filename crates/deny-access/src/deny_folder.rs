use std::fs;
use std::path::Path;

use crate::deny::Deny;
use crate::did_not_take::DidNotTake;
use crate::finish::finish;
use crate::kind::Kind;
use crate::platform;
use crate::refuse_link::refuse_link;
use crate::refused::refused;
use crate::took::Took;

impl Deny {
    pub fn folder(path: &Path) -> Result<Deny, DidNotTake> {
        refuse_link(path)?;
        let failed = |e: std::io::Error| refused(path, Took::ProbeFailed(e.kind()));
        let child = match fs::read_dir(path).map_err(failed)?.next() {
            None => None,
            Some(entry) => {
                let child = entry.map_err(failed)?.path();
                let kind = fs::metadata(&child).map_err(failed)?.file_type();
                Some((child, kind))
            }
        };
        let saved =
            platform::deny(path, Kind::Folder).map_err(|s| refused(path, Took::SetFailed(s)))?;
        let mut probes = vec![fs::read_dir(path).map(drop)];
        probes.extend(child.map(|(child, kind)| {
            if kind.is_dir() {
                fs::read_dir(child).map(drop)
            } else if kind.is_file() {
                fs::File::open(child).map(drop)
            } else {
                platform::probe_other(&child)
            }
        }));
        finish(path, saved, Took::from_probes(probes))
    }
}
