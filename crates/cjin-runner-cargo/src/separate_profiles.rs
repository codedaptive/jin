use crate::{rows_from_dep_info, CargoBuild};
use cjin_rows::RowSource;
use std::collections::BTreeSet;

pub(crate) fn separate_profiles(build: &mut CargoBuild, evaluator: &dyn RowSource, tracked: &BTreeSet<String>) -> Result<(), String> {
    let Some(name) = &build.library_target else { return Ok(()) };
    let Some(binary) = build.binaries.get(&format!("unit/{name}")) else { return Ok(()) };
    let info = binary.with_extension("d");
    let Some(harness) = rows_from_dep_info(&info, &build.workspace, &build.target_dir, evaluator, tracked)? else {
        build.unknown.get_or_insert_with(|| format!("{}: the dep-info Cargo wrote for {name}'s harness is gone, so what it was built from is unknown. Prove again when no other cargo is building in {}.", info.display(), build.target_dir.display()));
        return Ok(());
    };
    let sources: BTreeSet<_> = harness.iter().chain(&build.library).collect();
    build.graph.retain(|row| !sources.contains(row));
    Ok(())
}
