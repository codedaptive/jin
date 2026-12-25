use super::Database;
use cjin_store::Prune;

pub(super) fn prune_after_stop(db: &Database, request: &Prune) -> Result<(), String> {
    db.prune_walk(request, Database::unfaulted)
}
