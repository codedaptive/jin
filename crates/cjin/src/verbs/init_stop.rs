use super::init_met::init_met;

pub(super) fn init_stop(
    runners: &[cjin_cases::RunnerConfig],
    refused: &cjin_discovery::Refused,
) -> Option<String> {
    let (_, stopped) = refused.stopped.as_ref()?;
    let (mut lines, first_fault, build) = init_met(runners, refused);
    if let Some(build) = build {
        lines.push(build);
        return Some(format!("1:{}", lines.join("\n")));
    }
    if first_fault.is_none() || !cjin_runner::ended_by_stop(stopped) {
        lines.push(stopped.clone());
    }
    let message = lines.join("\n");
    Some(match first_fault {
        Some(fault) => fault.error(&message),
        None => message,
    })
}
