use super::{build_cargo, dep_info_gone::dep_info_gone, Cargo, CargoBuild};
use std::path::Path;

fn held_current(runner: &Cargo, build: &CargoBuild) -> bool {
    let outputs = runner.outputs.lock().unwrap_or_else(|e| e.into_inner());
    build.binaries.values().all(|binary| outputs.harness(runner, binary).is_ok())
}

impl Cargo<'_> {
    pub(super) fn build_with_dep_info(&self, root: &str, reason: &str, mut records: Option<&mut cjin_runner::BuildRecords>) -> Result<CargoBuild, cjin_runner::StepFault> {
        let held_stale = {
            let _shared = self.access.read().unwrap_or_else(|e| e.into_inner());
            let build = build_cargo(self, root, reason, records.as_deref_mut())?;
            if dep_info_gone(&build, Path::is_file).is_none() {
                if held_current(self, &build) {
                    return Ok(build);
                }
                true
            } else {
                false
            }
        };
        let _exclusive = self.access.write().unwrap_or_else(|e| e.into_inner());
        if held_stale {
            self.builds.lock().unwrap_or_else(|e| e.into_inner()).remove(root);
        } else {
            self.rebuild_once(root, &format!("{root}'s harness"), reason)?;
        }
        let mut build = build_cargo(self, root, reason, records)?;
        if let Some(why) = dep_info_gone(&build, Path::is_file) {
            build.unknown = Some(format!("{why}. Dep-info is still gone after Cargo built {root} again, so what it was built from is unknown."));
        }
        Ok(build)
    }
}
