use crate::prove::Run;
use crate::scope::within;
use crate::select::Selection;
use cjin_nodes::ROOT;
use cjin_report::{bound_message, Report};
use cjin_runner::Uncollected;

impl Run<'_> {
    pub(crate) fn uncollected(
        &mut self,
        files: Vec<(String, Uncollected)>,
        selections: &[(String, String, &Selection)],
        report: &mut Report,
    ) {
        for (_, Uncollected { path, output }) in files {
            if !self.uncollected_paths.insert(path.clone()) {
                continue;
            }
            let mut picked = self.scope.moved.contains(&path)
                || self.scope.reach.values().any(|reach| reach.tests.contains_key(&path));
            for (id, level, selection) in selections {
                if id != ROOT && !within(&self.scope.node(id).paths, &path) {
                    continue;
                }
                self.left.entry((id.clone(), level.clone())).or_default().insert(path.clone());
                picked |= selection.all.is_some() || selection.files.contains_key(&path);
            }
            self.picked_uncollected |= picked;
            let reason = if picked { "its tests cannot be built" } else { "the file is left out" };
            report.findings.push(format!("{path}: {reason}.\n{}", bound_message(output.trim())));
        }
    }
}
