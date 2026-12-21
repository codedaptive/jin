use crate::{status_keys::status_keys, CliTing};
use cjin_ting::NotReady;
use std::time::Instant;

impl CliTing {
    pub(crate) fn in_flight(&self, until: Option<Instant>) -> bool {
        let Ok((exit, stdout, _)) = self.call(&["status", "--json", &self.top.to_string_lossy()], None, until) else {
            return false;
        };
        exit.success() && serde_json::from_str(&stdout).is_ok_and(|status| {
            matches!(status_keys(&status), Some(NotReady::NotYet(_)))
        })
    }
}
