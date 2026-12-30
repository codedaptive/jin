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
        let file = cargo_path(binary, canonical)?;
        let Some((_, producer)) = self.files.get(&file) else { return Ok(Vec::new()) };
        let evaluator = runner.ctx.evaluator;
        let mut rows = Vec::new();
        for unit in &producer.closure {
            match runner.store.build_writes(store, unit) {
                Some(files) => rows.extend(files.into_iter().map(|name| evaluator.now(WT, &name))),
                None => {
                    let top = cargo_path(evaluator.top(), canonical)?;
                    if let Ok(relative) = file.strip_prefix(&top) {
                        rows.push(Row::new(WT, normal_path(&relative.to_string_lossy()), UNCHECKED));
                        continue;
                    }
                    let key = cargo_path(binary, plain_path::key)?;
                    rows.push(match key.strip_prefix(top) {
                        Ok(relative) => Row::new(
                            WT,
                            relative.iter().map(|part| part.to_string_lossy()).collect::<Vec<_>>().join("/"),
                            UNCHECKED,
                        ),
                        Err(_) => Row::new(cjin_rows::OUT, key.to_string_lossy(), UNCHECKED),
                    });
                }
            }
        }
        Ok(rows)
    }
}

#[cfg(test)]
#[path = "artifacts_written_tests.rs"]
mod tests;
