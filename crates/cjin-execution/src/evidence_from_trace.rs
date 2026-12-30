use cjin_rows::RunEvidence;

pub fn evidence_from_trace(run: &cjin_tracer::Traced) -> RunEvidence {
    RunEvidence {
        created: run.created.clone(),
        removed: run.removed.clone(),
        renamed: run.renamed.clone(),
        unresolved: run.unresolved_created.iter()
            .chain(&run.unresolved_removed)
            .chain(&run.unresolved_rename_from)
            .chain(&run.unresolved_rename_to)
            .cloned()
            .collect(),
    }
}
