use super::{build_saves::BuildSaves, read_save::ReadSave};
use cjin_store::BuildReads;

pub(super) fn save_units(
    sink: &mut dyn BuildSaves, store: &dyn BuildReads, reads: &[ReadSave], writes: &[(String, Vec<String>)],
) {
    for read in reads {
        match read {
            ReadSave::Kept { unit, artifact, rows } => sink.save_build_reads(store, unit, artifact, rows),
            ReadSave::Held { unit, artifact, rows, readers } => {
                sink.hold_build_reads(unit, artifact, rows, readers.clone());
            }
        }
    }
    for (unit, files) in writes {
        sink.save_build_writes(store, unit, files);
    }
}

#[cfg(test)]
#[path = "save_units_tests.rs"]
mod tests;
