use crate::calls::unmet::Unmet;
use crate::support::inputs::Inputs;
use crate::reads::next_serial::next_serial;
use crate::support::predicates::*;
use ccsrv_db::persistence_kit::{RowStore, TypedValue};
use ccsrv_db::{int_of, Db, DbError};
use cjin_store::{now_ms, output_cut, reason_kept, saved_outcome, SavedRun};

pub(super) struct Record {
    test: String,
    key: String,
    platform: String,
    duration_ms: Option<i64>,
    time: i64,
    observation: Values,
    output: Values,
}

impl Record {
    pub fn prepare(run: &SavedRun, id: &str, inputs: &mut Inputs, kind: Option<&str>) -> Result<Self, String> {
        inputs.link("test", run.test, run.key, run.rows)?;
        if let Some((name, hash, members)) = run.group {
            inputs.link("group", name, hash, members)?;
        }
        let time = now_ms();
        let identity = [("test", run.test), ("key", run.key)];
        let mut observation = values(
            &[("id", id), identity[0], identity[1], ("outcome", saved_outcome(kind, run.outcome, run.test, run.output)), ("caller", run.caller)],
            &[("forgotten", 0)],
        );
        if let Some(reason) = reason_kept(kind, run.outcome, run.test, run.output, run.reason.as_ref()) {
            observation.insert("reason".into(), TypedValue::Text(reason.to_string()));
        }
        let output = values(&[("id", id), ("text", &output_cut(run.output))], &[]);
        Ok(Self {
            test: run.test.to_string(), key: run.key.to_string(), platform: run.platform.to_string(), duration_ms: run.duration_ms,
            time, observation, output,
        })
    }

    pub fn write(
        mut self, store: &dyn RowStore, identity: &[String], versions: i64, build: Option<&str>,
        ended_ms: Option<i64>, unread: &mut Vec<Unmet>,
    ) -> Result<(), DbError> {
        self.observation.insert("versions".into(), TypedValue::Int(versions));
        if let Some(build) = build {
            self.observation.insert("build".into(), TypedValue::Text(build.to_string()));
        }
        let which = eq("registrations", "test", &self.test);
        let last = store.query("registrations", Some(&which), &[], None, None).map_err(Db::kit)?
            .iter().map(|row| int_of(row, "time")).max();
        let initial = ended_ms.unwrap_or(self.time);
        let time = last.map_or(initial, |last| initial.max(last.saturating_add(1)));
        self.observation.insert("time".into(), TypedValue::Int(ended_ms.unwrap_or(time)));
        let mut registration = values(
            &[("test", self.test.as_str()), ("key", self.key.as_str()), ("platform", self.platform.as_str())],
            &[("time", time)],
        );
        let duration = self.duration_ms.map_or(TypedValue::Null, TypedValue::Int);
        registration.insert("duration_ms".into(), duration.clone());
        self.observation.insert("duration_ms".into(), duration);
        store.upsert("registrations", registration, identity).map_err(Db::kit)?;
        let serial = TypedValue::Int(next_serial(store, &["observations", "outputs"], unread)?);
        self.observation.insert("serial".into(), serial.clone());
        self.output.insert("serial".into(), serial);
        store.insert("observations", self.observation).map_err(Db::kit)?;
        store.insert("outputs", self.output).map_err(Db::kit)?;
        Ok(())
    }
}
