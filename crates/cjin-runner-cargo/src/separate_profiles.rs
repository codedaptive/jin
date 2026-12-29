use crate::{dep_gap_note::dep_gap_note, dep_rows, CargoBuild, DepRows};
use cjin_rows::RowSource;
use std::collections::BTreeSet;

pub(crate) fn separate_profiles(build: &mut CargoBuild, evaluator: &dyn RowSource, tracked: &BTreeSet<String>) -> Result<(), String> {
    let Some(name) = &build.library_target else { return Ok(()) };
    let Some(binary) = build.binaries.get(&format!("unit/{name}")) else { return Ok(()) };
    let info = binary.with_extension("d");
    let harness = match dep_rows(std::slice::from_ref(&info), &build.workspace, &build.target_dir, evaluator, tracked) {
        DepRows::Read(rows) => rows,
        DepRows::Unknown(gap) => {
            build.unknown.get_or_insert_with(|| dep_gap_note(&gap, &info, &format!("{name}'s harness"), &build.target_dir));
            return Ok(());
        }
    };
    let sources: BTreeSet<_> = harness.iter().chain(&build.library).collect();
    build.graph.retain(|row| !sources.contains(row));
    Ok(())
}
