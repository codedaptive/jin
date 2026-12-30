use crate::{tests_left, Ran, MARK_DEADLINE};

pub fn late_reports(ran: Ran) -> String {
    let (prefix, run, tests) = match ran {
        Ran::Listing { root, tests_left } => ("Listing ", root, tests_left),
        Ran::Test { id, tests_left } => ("", id, tests_left),
    };
    let left = if tests.is_empty() {
        tests_left(tests)
    } else {
        format!("left to run: {}", tests.join(", "))
    };
    format!(
        "the system’s reports of changes during {prefix}{run} came late (past {} seconds); not kept, {left}.",
        MARK_DEADLINE.as_secs()
    )
}
