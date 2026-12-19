use crate::{longer_minutes::longer_minutes, test_deadline};

pub fn slow_test(took_ms: Option<i64>) -> String {
    let limit = test_deadline();
    let seconds = limit.as_secs();
    let what = match took_ms {
        None => format!("it ran past the {seconds} s limit on one test and was stopped"),
        Some(ms) => format!("it took {:.1} s, past the {seconds} s limit on one test, though its file's run finished", ms as f64 / 1000.0),
    };
    format!("{what}: the test is slow. Make it faster, or split it; slower path: [limits] test = \"{}m\" in jin.toml", longer_minutes(limit))
}

#[cfg(test)]
#[path = "slow_test_tests.rs"]
mod tests;
