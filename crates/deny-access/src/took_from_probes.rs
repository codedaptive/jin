use std::io::{self, ErrorKind};

use crate::took::Took;

impl Took {
    pub fn from_probes(probes: impl IntoIterator<Item = io::Result<()>>) -> Took {
        let mut probed = false;
        let mut other = None;
        for probe in probes {
            probed = true;
            match probe {
                Ok(()) => return Took::StillReads,
                Err(e) if e.kind() == ErrorKind::PermissionDenied => {}
                Err(e) => {
                    other.get_or_insert(e.kind());
                }
            }
        }
        match (probed, other) {
            (false, _) => Took::ProbeFailed(ErrorKind::InvalidInput),
            (true, Some(kind)) => Took::ProbeFailed(kind),
            (true, None) => Took::Denied,
        }
    }
}
