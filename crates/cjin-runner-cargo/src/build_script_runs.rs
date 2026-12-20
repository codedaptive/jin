use super::{artifacts::Artifacts, products::Producer};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

impl Artifacts {
    pub(super) fn build_script_runs(
        &mut self,
        mut scripts: BTreeMap<String, BTreeMap<String, Producer>>,
        runs: BTreeMap<String, Vec<PathBuf>>,
    ) {
        for (package, dirs) in runs {
            let Some(units) = scripts.remove(&package) else { continue };
            let mut producers = units.into_values();
            let Some(mut producer) = producers.next() else { continue };
            producer.also = producers.collect();
            for dir in dirs {
                let Some(run) = dir.parent() else { continue };
                self.generated(&dir, &producer);
                for file in ["output", "root-output", "invoked.timestamp", "stderr"] {
                    self.add(&run.join(file), producer.clone());
                }
            }
        }
    }

    fn generated(&mut self, dir: &Path, producer: &Producer) {
        let Ok(entries) = std::fs::read_dir(dir) else { return };
        for entry in entries.flatten() {
            let Ok(kind) = entry.file_type() else { continue };
            if kind.is_dir() { self.generated(&entry.path(), producer); }
            if kind.is_file() { self.add(&entry.path(), producer.clone()); }
        }
    }
}

#[cfg(test)]
#[path = "build_script_runs_tests.rs"]
mod tests;
