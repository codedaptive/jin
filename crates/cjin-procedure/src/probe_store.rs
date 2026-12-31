use cjin_discovery::MissingStore;
use cjin_store::History;

pub(crate) fn probe_store(missing: &MissingStore) {
    let _ = missing.pending_of(&[]);
}
