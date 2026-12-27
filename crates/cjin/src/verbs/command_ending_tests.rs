// codechi:test zut
use super::command_ending;

#[test]
fn command_ending_formats_each_exit() {
    let cases = [
        (4, "cause\ntool fault: git; slower path: g", None, None,
            "cause\ncjin: tool fault: git; slower path: g"),
        (4, "cause\ntool fault: git; slower path: g", None, Some("held"),
            "held\ncause\ncjin: tool fault: git; slower path: g"),
        (4, "cause\ntool fault: git; slower path: g", Some("stopped"), None,
            "stopped\ncause\ncjin: tool fault: git; slower path: g"),
        (4, "cause\ntool fault: git; slower path: g", Some("stopped"), Some("held"),
            "held\nstopped\ncause\ncjin: tool fault: git; slower path: g"),
        (5, "not finished", Some("stopped"), Some("held"),
            "held\nnot finished\nstopped Repeat the same command."),
        (5, "not finished", None, None, "not finished"),
        (5, "", Some("stopped"), None, "stopped Repeat the same command."),
        (1, "invalid", Some("stopped"), Some("held"), "held\nstopped\ninvalid"),
        (1, "invalid", None, None, "invalid"),
    ];
    let mut failures = Vec::new();
    for (row, (exit, message, stop, held, expected)) in cases.into_iter().enumerate() {
        let actual = command_ending(exit, message, stop.map(str::to_owned), held.map(str::to_owned));
        if actual != expected {
            failures.push(format!("row {row}: expected {expected:?}, got {actual:?}"));
        }
        if exit == 4 {
            let lines: Vec<_> = actual.lines().collect();
            if lines.last().is_none_or(|line| !line.starts_with("cjin: "))
                || lines.iter().take(lines.len().saturating_sub(1)).any(|line| line.starts_with("cjin: "))
            {
                failures.push(format!("row {row}: only the last line must start with cjin: {actual:?}"));
            }
        } else if actual.lines().any(|line| line.starts_with("cjin: ")) {
            failures.push(format!("row {row}: no line may start with cjin: {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
