//! Recording one `prove`.

use super::predicates::{new_id, values};
use ccsrv_db::Db;

/// What one invocation did.
pub struct Invocation<'a> {
    pub caller: &'a str,
    pub kind: &'a str,
    pub reason: &'a str,
    pub picked: i64,
    pub answered: i64,
    pub ran: i64,
    pub refused: i64,
    pub seconds: i64,
}

/// Appends the invocation's row.
pub fn save_invocation(db: &Db, call: &Invocation) -> Result<(), String> {
    db.write(|store| {
        let id = new_id();
        let row = values(
            &[("id", &id), ("caller", call.caller), ("kind", call.kind), ("reason", call.reason)],
            &[("picked", call.picked), ("answered", call.answered), ("ran", call.ran), ("refused", call.refused), ("seconds", call.seconds)],
        );
        store.insert("invocations", row).map(|_| ()).map_err(Db::kit)
    })
    .map_err(|e| e.to_string())
}
