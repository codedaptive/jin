use std::time::Duration;

pub fn stopped_text(what: &str, limit: Duration, bounded: bool, reason: &str) -> String {
    if bounded {
        return format!("{what} was stopped at the bound --within gave this invocation, with every process it started. Give a larger --within, or none.");
    }
    let s = limit.as_secs();
    let slower = if reason == "git" {
        "the same command once git answers".to_owned()
    } else {
        let m = limit.as_nanos().div_ceil(Duration::from_secs(30).as_nanos()).max(1);
        format!("[limits] build = \"{m}m\" in jin.toml")
    };
    format!("4:{what} was stopped at the {s} s deadline, with every process it started.\n\
             tool fault: {reason}; slower path: {slower}")
}

#[cfg(test)]
#[path = "stopped_text_tests.rs"]
mod tests;
