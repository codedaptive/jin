use super::{build_cargo, dep_info_gone::dep_info_gone, Cargo, CargoBuild};
use std::path::Path;
use std::time::Instant;

impl Cargo<'_> {
    pub(super) fn build_with_dep_info(&self, root: &str, reason: &str, end: Option<Instant>) -> Result<CargoBuild, String> {
        {
            let _shared = self.access.read().unwrap_or_else(|e| e.into_inner());
            let build = build_cargo(self, root, reason, end)?;
            if dep_info_gone(&build, Path::is_file).is_none() {
                return Ok(build);
            }
        }
        let _exclusive = self.access.write().unwrap_or_else(|e| e.into_inner());
        self.rebuild_once(root, &format!("{root}'s harness"), reason, end)?;
        let mut build = build_cargo(self, root, reason, end)?;
        if let Some(why) = dep_info_gone(&build, Path::is_file) {
            build.unknown = Some(format!("{why}. Dep-info is still gone after Cargo built {root} again, so what it was built from is unknown."));
        }
        Ok(build)
    }
}
