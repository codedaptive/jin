use super::{rows_from_dep_info, Cargo, Row, TestCase, TestKind};

impl Cargo<'_> {
    pub(super) fn before_rows(&self, case: &TestCase) -> Vec<Row> {
        let TestKind::Cargo { root, kind, target, .. } = &case.kind else { return Vec::new() };
        if kind == "doc" {
            return Vec::new();
        }
        let found = match self.builds.lock().unwrap_or_else(|e| e.into_inner()).get(root) {
            Some(Ok(build)) => build.binary(root, kind, target).ok()
                .map(|binary| (binary.to_owned(), build.workspace.clone(), build.target_dir.clone())),
            _ => None,
        };
        let Some((binary, workspace, target_dir)) = found else { return Vec::new() };
        let Ok(Some(mut rows)) = rows_from_dep_info(
            &binary.with_extension("d"), &workspace, &target_dir, self.ctx.evaluator, self.ctx.tracked,
        ) else {
            return Vec::new();
        };
        let outputs = self.outputs.lock().unwrap_or_else(|e| e.into_inner());
        let Ok(Some(inputs)) = outputs.harness(self, &binary) else {
            return Vec::new();
        };
        rows.extend(inputs);
        rows.extend(outputs.written(self, &binary));
        rows
    }
}
