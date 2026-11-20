use crate::broken::find_broken;
use crate::Verdict;

/// The verdict of a `command` check's run (spec s10). A line of `output` with one of the check's `broken_when`
/// phrases makes it `broken`, with that line as the reason; so does a run killed by a signal (`exit_code` None).
/// Otherwise exit 0 is `proven` and any other code `failed`. A command gives no test entries, so it can never be
/// `no tests`.
pub fn command_verdict(exit_code: Option<i32>, output: &str, broken_when: &[String]) -> Verdict {
    if let Some(reason) = find_broken(output, &[], broken_when) {
        return Verdict::Broken { reason };
    }
    match exit_code {
        None => Verdict::Broken { reason: "the run was killed by a signal".to_string() },
        Some(0) => Verdict::Proven,
        Some(_) => Verdict::Failed,
    }
}
