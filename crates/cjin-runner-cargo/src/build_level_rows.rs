use cjin_execution::Execution;
use cjin_rows::{Row, WT};

pub(crate) fn build_level_rows(ctx: &Execution<'_>, root: &str) -> Vec<Row> {
    [cjin_cases::path_join(root, "Cargo.toml"), "Cargo.toml".into(), ".cargo/config.toml".into(), ".cargo/config".into()]
        .iter()
        .map(|f| ctx.evaluator.now(WT, f))
        .collect()
}
