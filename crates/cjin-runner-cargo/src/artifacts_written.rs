use super::artifacts::Artifacts;
use super::products::Producer;
use super::Cargo;
use cjin_rows::{Row, WT};
use std::path::Path;

impl Artifacts {
    pub(super) fn written(&self, runner: &Cargo, binary: &Path) -> Vec<Row> {
        let Some(store) = runner.reads else { return Vec::new() };
        let Some((_, producer)) = self.files.get(&cjin_runner::resolved(binary)) else { return Vec::new() };
        units(producer)
            .into_iter()
            .flat_map(|unit| runner.store.build_writes(store, unit))
            .map(|name| runner.ctx.evaluator.now(WT, &name))
            .collect()
    }
}

fn units(producer: &Producer) -> Vec<&str> {
    producer.closure.iter().map(String::as_str).collect()
}

#[cfg(test)]
#[path = "artifacts_written_tests.rs"]
mod tests;
