//! Prepare a run's identity, observation and log together.
use super::{inputs::Inputs, predicates::*};
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{Db, DbError};
use cjin_store::SavedRun;

pub(super) struct Record {
    registration: Values,
    observation: Values,
    output: Values,
}

impl Record {
    /// Preserve the full failure and the last 64 Ki characters of a successful run.
    pub fn prepare(run: &SavedRun, id: &str, inputs: &mut Inputs) -> Result<Self, String> {
        inputs.link("test", run.test, run.key, run.rows)?;
        if let Some((name, hash, members)) = run.group {
            inputs.link("group", name, hash, members)?;
        }
        let time = now_ms();
        let identity = [("test", run.test), ("key", run.key)];
        let registration = values(
            &[identity[0], identity[1], ("platform", run.platform)],
            &[("duration_ms", run.duration_ms), ("time", time)],
        );
        let observation = values(
            &[("id", id), identity[0], identity[1], ("outcome", run.outcome), ("caller", run.caller)],
            &[("forgotten", 0), ("time", time)],
        );
        let kept = if run.outcome == "pass" {
            run.output.char_indices().rev().nth(64 * 1024 - 1).map_or(run.output, |(i, _)| &run.output[i..])
        } else {
            run.output
        };
        let output = values(&[("id", id), ("text", kept)], &[]);
        Ok(Self { registration, observation, output })
    }

    /// Every new observation gets its own output, even when it reuses a registration.
    pub fn write(self, store: &dyn RowStore, identity: &[String]) -> Result<(), DbError> {
        store.upsert("registrations", self.registration, identity).map_err(Db::kit)?;
        store.insert("observations", self.observation).map_err(Db::kit)?;
        store.insert("outputs", self.output).map_err(Db::kit)?;
        Ok(())
    }
}
