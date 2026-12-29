use super::artifacts::Artifacts;
use super::Cargo;
use crate::cargo_path;
use cjin_cases::normal_path;
use cjin_rows::{Row, UNCHECKED, WT};
use plain_path::canonical;
use std::path::Path;

impl Artifacts {
    pub(super) fn written(&self, runner: &Cargo, binary: &Path) -> Result<Vec<Row>, String> {
        let Some(store) = runner.reads else { return Ok(Vec::new()) };
        let binary = cargo_path(binary, canonical)?;
        let Some((_, producer)) = self.files.get(&binary) else { return Ok(Vec::new()) };
        let evaluator = runner.ctx.evaluator;
        let mut rows = Vec::new();
        for unit in &producer.closure {
            match runner.store.build_writes(store, unit) {
                Some(files) => rows.extend(files.into_iter().map(|name| evaluator.now(WT, &name))),
                None => {
                    let top = cargo_path(evaluator.top(), canonical)?;
                    let relative = binary.strip_prefix(top).unwrap_or(&binary);
                    rows.push(Row::new(WT, normal_path(&relative.to_string_lossy()), UNCHECKED));
                }
            }
        }
        Ok(rows)
    }
}

#[cfg(test)]
#[path = "artifacts_written_tests.rs"]
mod tests;
