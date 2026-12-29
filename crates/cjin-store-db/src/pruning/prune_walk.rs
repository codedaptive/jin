use super::bounded_walk::bounded_walk;
use crate::support::among_ints::among_ints;
use crate::support::predicates::{keys, values};
use crate::walk::Walk;
use crate::Database;
use ccsrv_db::{text_of, Db, DbError};
use cjin_store::Prune;
use std::time::{Duration, Instant};

const BUDGET: Duration = Duration::from_secs(2);
const BATCH_TIME: Duration = Duration::from_millis(250);
const BATCH: usize = 50;

impl Database {
    pub(crate) fn prune_walk(
        &self, request: &Prune, guard: fn(&Self) -> Result<(), String>,
    ) -> Result<(), String> {
        self.refuse_read_only("prune")?;
        guard(self)?;
        let Some(live) = &request.live else { return Ok(()) };
        let start = Instant::now();
        let started = self.call_state().start().map(|s| s.started_ms);
        let mut walk = Walk::new(live, started, self.8.clone());
        let walked = bounded_walk(BUDGET.min(self.deadline().limit()), BATCH_TIME, BATCH, || start.elapsed(), |run| {
            self.write_guarded("prune", guard, |store| {
                walk.prepare(store, request)?;
                let slot = among_ints("prune_cursor", "slot", &[1]);
                let rows = store.query("prune_cursor", Some(&slot), &[], Some(1), None).map_err(Db::kit)?;
                let mut cursor: Vec<String> = rows.first().and_then(|row| {
                    serde_json::from_str(&text_of(row, "cursor")).ok()
                }).unwrap_or_default();
                let done = run(&mut || {
                    let Some(next) = walk.advance(store, &cursor)? else { return Ok(true) };
                    cursor = next;
                    Ok(false)
                })?;
                if done {
                    store.delete("prune_cursor", &slot).map_err(Db::kit)?;
                } else {
                    let text = serde_json::to_string(&cursor).map_err(|e| DbError::Backend(e.to_string()))?;
                    let row = values(&[("cursor", &text)], &[("slot", 1)]);
                    store.upsert("prune_cursor", row, &keys(&["slot"])).map_err(Db::kit)?;
                }
                Ok(done)
            })
        });
        self.meet(walk.unread);
        walked.map(|_| ()).map_err(|e| self.failure("prune", e))
    }
}
