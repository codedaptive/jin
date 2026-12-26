use cjin_rows::Reason;

pub fn run_reason(clear: bool, code: Option<i32>, signal: Option<i32>, limit: bool) -> Reason {
    match (limit, clear, signal, code) {
        (true, ..) => Reason::Limit,
        (_, true, ..) => Reason::Reported,
        (_, _, Some(n), _) => Reason::Signal(crate::signal_name(n)),
        (_, _, _, Some(c)) if c != 0 => Reason::Exit(c),
        _ => Reason::Unclear,
    }
}

#[cfg(test)]
#[path = "run_reason_tests.rs"]
mod tests;
