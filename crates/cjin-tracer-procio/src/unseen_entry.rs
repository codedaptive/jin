use procio::UnseenWhy;

pub(crate) fn unseen_entry(unseen: &procio::Unseen) -> String {
    let program = &unseen.program;
    match &unseen.why {
        UnseenWhy::TracerCannotStart(Some(reason)) => {
            cjin_tracer::cannot_start_entry(&program.to_string_lossy(), reason)
        }
        UnseenWhy::TracerCannotStart(None) => format!("{} (TracerCannotStart)", program.display()),
        why => format!("{} ({why:?})", program.display()),
    }
}
