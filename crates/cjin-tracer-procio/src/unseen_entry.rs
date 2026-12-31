use procio::UnseenWhy;

pub(crate) fn unseen_entry(unseen: &procio::Unseen, fault: Option<&str>) -> String {
    let program = &unseen.program;
    match &unseen.why {
        UnseenWhy::TracerCannotStart(reason) => match reason.as_deref().or(fault) {
            Some(reason) => cjin_tracer::cannot_start_entry(&program.to_string_lossy(), reason),
            None => format!("{} (TracerCannotStart)", program.display()),
        },
        why => format!("{} ({why:?})", program.display()),
    }
}
