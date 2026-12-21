use super::{inputs::Inputs, predicates::*};
use ccsrv_db::persistence_kit::RowStore;
use ccsrv_db::{int_of, Db, DbError};
use cjin_store::{cut_output, SavedRun, SKIPPED};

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
    pub fn prepare(run: &SavedRun, id: &str, inputs: &mut Inputs) -> Result<Self, String> {
        inputs.link("test", run.test, run.key, run.rows)?;
        if let Some((name, hash, members)) = run.group {
            inputs.link("group", name, hash, members)?;
        }
        let time = now_ms();
        let identity = [("test", run.test), ("key", run.key)];
        let Ok(skipped) = cjin_rows::skip(run.outcome, || Ok::<_, std::convert::Infallible>([run.output]));
        let outcome = if skipped { SKIPPED } else { run.outcome };
        let observation = values(
            &[("id", id), identity[0], identity[1], ("outcome", outcome), ("caller", run.caller)],
            &[("forgotten", 0), ("time", time)],
        );
        let output = values(&[("id", id), ("text", &cut_output(run.output))], &[]);
        Ok(Self {
            test: run.test.to_string(), key: run.key.to_string(), platform: run.platform.to_string(), duration_ms: run.duration_ms,
            time, observation, output,
        })
    }

    pub fn write(mut self, store: &dyn RowStore, identity: &[String], versions: i64) -> Result<(), DbError> {
        self.observation.insert("versions".into(), ccsrv_db::persistence_kit::TypedValue::Int(versions));
        let which = eq("registrations", "test", &self.test);
        let last = store.query("registrations", Some(&which), &[], None, None).map_err(Db::kit)?
            .iter().map(|row| int_of(row, "time")).max();
        let time = last.map_or(self.time, |last| self.time.max(last + 1));
        self.observation.insert("time".into(), ccsrv_db::persistence_kit::TypedValue::Int(time));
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
