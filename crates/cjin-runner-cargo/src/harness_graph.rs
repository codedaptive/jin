use super::{Cargo, CargoBuild};

impl Cargo<'_> {
    pub(super) fn harness_graph(&self, build: &CargoBuild, root: &str, kind: &str, target: &str) -> Result<Vec<cjin_rows::Row>, cjin_runner::StepFault> {
        let binary = build.binary(root, kind, target).ok().map(|path| crate::cargo_path(path, plain_path::canonical)).transpose()?;
        let links = binary.and_then(|path| self.outputs.lock().unwrap_or_else(|e| e.into_inner()).files.get(&path)
            .and_then(|(_, producer)| producer.links.clone()));
        if let Some(links) = links {
            let meta = self.workspace_meta(root).inspect_err(|_| self.carry_meta_fault(root, root))?;
            return Ok(super::cargo_graph::cargo_graph(self, &meta, root, super::cargo_graph::Compilation::Harness, Some(&links))?.0);
        }
        let mut members = build.graph.clone();
        if kind != "unit" || build.library_target.as_deref() != Some(target) {
            members.extend(build.library.iter().cloned());
        }
        Ok(members)
    }
}
