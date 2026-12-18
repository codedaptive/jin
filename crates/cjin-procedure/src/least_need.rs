use cjin_cases::TestCase;
use cjin_launch::Launch;
use std::time::Duration;

pub(crate) fn least_need(launch: &Launch, to_run: &[(TestCase, Vec<String>)]) -> Duration {
    to_run.iter()
        .map(|case| launch.first_need(std::slice::from_ref(case)))
        .min()
        .unwrap_or(Duration::ZERO)
}
