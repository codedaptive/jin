use checks::{CheckIndex, Problem, Receipts};
use receipts::ReceiptsMode;

pub(crate) fn store_mode(index: &CheckIndex<'_>, problems: &[Problem]) -> ReceiptsMode {
    if problems.iter().any(|p| p.file == "jin.toml" && p.what.starts_with("`receipts`")) {
        return ReceiptsMode::NotSettled;
    }
    match index.receipts() {
        Receipts::Local => ReceiptsMode::Local { ccjin: env!("CARGO_PKG_VERSION").to_owned() },
        Receipts::Shared => ReceiptsMode::Shared,
    }
}
