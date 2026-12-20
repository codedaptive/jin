use crate::cases::id_path;
use crate::left_out_root::left_out_root;
use crate::scope::{within, Scope};
use crate::select::Selection;
use cjin_cases::{RunnerConfig, TestCase};
use cjin_nodes::ROOT;
use std::collections::BTreeSet;

pub(crate) fn targets(scope: &Scope, id: &str, runner: &RunnerConfig, root: &str, picked: &Selection) -> (Vec<String>, Vec<String>) {
    reach(scope, id, runner, root, picked).into_iter().partition(|target| !left_out_root(target, &scope.left_out, &scope.left_out_folders))
}

fn reach(scope: &Scope, id: &str, runner: &RunnerConfig, root: &str, picked: &Selection) -> Vec<String> {
    if !scope.overlaps(id, root) {
        return Vec::new();
    }
    let inside = |path: &str| within(&[root.to_string()], path);
    if picked.all.is_none() && (id == ROOT && runner.kind == "pytest" || runner.kind == "swift") {
        let source = if runner.kind == "swift" { ".swift" } else { ".py" };
        let mut named: BTreeSet<String> = picked.files.keys().chain(picked.uncertain.keys()).filter(|f| inside(f)).cloned().collect();
        named.extend(picked.ids.keys().filter_map(|test| TestCase::parse(test, runner)).map(|case| id_path(&case)).filter(|p| inside(p)));
        named.extend(scope.touched_undeclared().into_iter().filter(|f| inside(f) && scope.overlaps(id, f)));
        return named.into_iter().filter_map(|f| match f.strip_suffix('/') {
            Some(folder) => Some(folder.to_string()),
            None if !f.ends_with(source) => None,
            None if runner.kind == "swift" => Some(crate::swift_listing_root::swift_listing_root(root, &f)),
            None => Some(f),
        }).collect::<BTreeSet<_>>().into_iter().collect();
    }
    let paths = &scope.node(id).paths;
    if id != ROOT && matches!(runner.kind.as_str(), "pytest" | "swift") && !within(paths, root) {
        return paths.iter().filter(|path| inside(path)).cloned().collect();
    }
    vec![root.to_string()]
}
