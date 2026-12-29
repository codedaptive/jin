use crate::Database;
use cjin_store::Prune;

pub(crate) fn prune_after_stop(db: &Database, request: &Prune) -> Result<(), String> {
    db.prune_walk(request, Database::unfaulted)
}
