use super::build_reads::{write_build_reads, write_build_writes};
use super::{PendingBuilds, State};

pub(super) fn apply_builds(state: &mut State, builds: &PendingBuilds) -> bool {
    let mut changed = false;
    for (unit, artifact, rows) in &builds.reads {
        changed |= write_build_reads(state, unit, artifact, rows, |_| builds.read_stamp());
    }
    for (unit, files) in &builds.writes {
        changed |= write_build_writes(state, unit, files);
    }
    changed
}
