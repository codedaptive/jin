use cjin_report::Feedback;
use cjin_store::{Finding, Store};

pub(super) fn store_feedback(db: &dyn Store, found: &[Feedback]) -> Result<(), String> {
    let messages: Vec<_> = found.iter().map(|f| Finding::Feedback {
        kind: &f.kind, tests: &f.tests, message: f.text(),
    }).collect();
    db.save_findings(&messages)
}
