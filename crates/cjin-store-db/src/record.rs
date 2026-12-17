//! Prepare a run's identity, observation and log together.
use super::{inputs::Inputs, predicates::*};
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{int_of, Db, DbError};
use cjin_store::SavedRun;

pub(super) struct Record {
    test: String,
    key: String,
    platform: String,
    duration_ms: i64,
    time: i64,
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
        Ok(Self {
            test: run.test.to_string(), key: run.key.to_string(), platform: run.platform.to_string(), duration_ms: run.duration_ms,
            time, observation, output,
        })
    }

    /// Every new observation gets its own output, even when it reuses a registration. The registration's `time` is a
    /// sequence for its test: past every registration of the test stored before, in the same transaction, so the
    /// newest registration is the one saved last even when two saves share a millisecond.
    pub fn write(self, store: &dyn RowStore, identity: &[String]) -> Result<(), DbError> {
        let which = eq("registrations", "test", &self.test);
        let last = store.query("registrations", Some(&which), &[], None, None).map_err(Db::kit)?
            .iter().map(|row| int_of(row, "time")).max();
        let time = last.map_or(self.time, |last| self.time.max(last + 1));
        let registration = values(
            &[("test", self.test.as_str()), ("key", self.key.as_str()), ("platform", self.platform.as_str())],
            &[("duration_ms", self.duration_ms), ("time", time)],
        );
        store.upsert("registrations", registration, identity).map_err(Db::kit)?;
        store.insert("observations", self.observation).map_err(Db::kit)?;
        store.insert("outputs", self.output).map_err(Db::kit)?;
        Ok(())
    }
}
