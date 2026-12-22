use super::{config_chain::config_chain, toolchain_env, Execution, Row, WT};
use std::path::Path;

pub(super) fn build_level_rows(ctx: &Execution<'_>, root: &str) -> Vec<Row> {
    let evaluator = ctx.evaluator;
    let top = evaluator.top();
    let mut rows = Vec::new();
    for dir in Path::new(&cjin_cases::normal_path(root)).ancestors() {
        rows.push(evaluator.now(WT, &cjin_cases::path_join(&dir.to_string_lossy(), "Cargo.toml")));
    }
    for dir in top.ancestors().skip(1) {
        let path = dir.join("Cargo.toml");
        if evaluator.declared_outside(&path) {
            rows.push(evaluator.now(cjin_rows::OUT, &path.to_string_lossy()));
        }
    }
    let [(_, cargo_home), _] = toolchain_env(cfg!(windows), |k| std::env::var(k).ok());
    for path in config_chain(top, &top.join(cargo_home)) {
        if let Ok(relative) = path.strip_prefix(top) {
            rows.push(evaluator.now(WT, &relative.to_string_lossy().replace('\\', "/")));
        } else if evaluator.declared_outside(&path) {
            rows.push(evaluator.now(cjin_rows::OUT, &path.to_string_lossy()));
        }
    }
    rows
}
