use crate::CliTing;
use std::time::Instant;

impl CliTing {
    pub(crate) fn lower_call_end(&self, until: Instant) {
        let mut end = self.call_end.lock().unwrap_or_else(|e| e.into_inner());
        *end = Some((*end).map_or(until, |current| current.min(until)));
    }
}
