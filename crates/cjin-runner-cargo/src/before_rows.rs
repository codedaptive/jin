use super::{dep_rows, Cargo, DepRows, Row, TestCase, TestKind};

impl Cargo<'_> {
    pub(super) fn before_rows(&self, case: &TestCase) -> Result<Vec<Row>, String> {
        let TestKind::Cargo { root, kind, target, .. } = &case.kind else { return Ok(Vec::new()) };
        if kind == "doc" {
            return Ok(Vec::new());
        }
        let found = match self.builds.lock().unwrap_or_else(|e| e.into_inner()).get(root) {
            Some(Ok(build)) => build.binary(root, kind, target).ok()
                .map(|binary| (binary.to_owned(), build.workspace.clone(), build.target_dir.clone())),
            _ => None,
        };
        let Some((binary, workspace, target_dir)) = found else { return Ok(Vec::new()) };
        let DepRows::Read(mut rows) = dep_rows(
            &[binary.with_extension("d")], &workspace, &target_dir, self.ctx.evaluator, self.ctx.tracked,
        ) else {
            return Ok(Vec::new());
        };
        let outputs = self.outputs.lock().unwrap_or_else(|e| e.into_inner());
        let Ok(Some(inputs)) = outputs.harness(self, &binary) else {
            return Ok(Vec::new());
        };
        rows.extend(inputs);
        rows.extend(outputs.written(self, &binary)?);
        Ok(rows)
    }
}
