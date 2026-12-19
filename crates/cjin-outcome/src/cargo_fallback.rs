pub(super) fn cargo_fallback(code: i32, name: &str, own: &str) -> (String, String) {
    let prefix = format!("test {name} ");
    let mut reports = own.lines().filter_map(|line| line.strip_prefix(&prefix)?.strip_prefix("..."));
    let Some(report) = reports.next() else {
        return ("error".into(), format!("the run reported nothing of {name}"));
    };
    let count = 1 + reports.count();
    if count > 1 {
        return ("error".into(), format!("{name} was reported {count} times"));
    }
    let status = report.trim();
    let outcome = match status {
        "ignored" => return ("skipped".into(), String::new()),
        s if s.starts_with("ignored, ") => return ("skipped".into(), String::new()),
        "" => return ("error".into(), format!("{name} started but its own lines never said how it ended")),
        "ok" if code == 0 => "pass",
        "FAILED" if code != 0 => "fail",
        _ => return ("error".into(), format!("{name} reported {status} but exited {code}")),
    };
    (outcome.into(), format!("{name}'s output could not be matched line by line; its own line and exit status {code} agree"))
}
