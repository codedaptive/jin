use super::init_met::init_met;

pub(super) fn init_failures(
    runners: &[cjin_cases::RunnerConfig],
    refused: &cjin_discovery::Refused,
) -> Result<Vec<String>, String> {
    let (mut lines, first_fault, build) = init_met(runners, refused);
    if let Some(build) = build {
        lines.push(build);
        return Err(format!("1:{}", lines.join("\n")));
    }
    match first_fault {
        Some(fault) => Err(fault.error(&lines.join("\n"))),
        None => Ok(lines),
    }
}
