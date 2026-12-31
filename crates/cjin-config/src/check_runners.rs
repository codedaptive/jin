use cjin_cases::JinConfig;

pub(super) fn check_runners(config: &JinConfig) -> Result<(), String> {
    for (i, runner) in config.runners.iter().enumerate() {
        let name = &runner.name;
        if name.is_empty() || name.contains(char::is_whitespace) {
            return Err(format!("[[runner]] name: {name:?} is not a name of one word."));
        }
        if name.contains(':') {
            return Err(format!("[[runner]] name: {name:?} holds ':', which ends a runner's name in a test id."));
        }
        if config.runners[..i].iter().any(|r| r.name == *name) {
            return Err(format!("[[runner]] name: {name:?} is declared twice."));
        }
    }
    Ok(())
}

#[cfg(test)]
#[path = "check_runners_tests.rs"]
mod tests;
