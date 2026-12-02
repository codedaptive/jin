use super::{runs_line, RunsCall, RunsCheck};

#[test]
fn wo_cli_67_runs_line() {
    let checks = vec![
        RunsCheck { check: "unit".into(), receipt: Some("abc".into()), answered: true, verdict: "proven".into(), started_ms: Some(1000), wall_seconds: Some(2.5) },
        RunsCheck { check: "lint".into(), receipt: None, answered: false, verdict: "unproven".into(), started_ms: None, wall_seconds: None },
    ];
    let rows = [
        (Some("session-1"), Some("/work/repo"), r#"{"time":"1970-01-01T00:00:00Z","top":"/work/repo","folder":"/work/repo/sub","session":"session-1","checks":[{"id":"unit","receipt":"abc","answered":true,"verdict":"proven","started_ms":1000,"wall_seconds":2.5},{"id":"lint","receipt":null,"answered":false,"verdict":"unproven","started_ms":null,"wall_seconds":null}]}"#),
        (None, None, r#"{"time":"1970-01-01T00:00:00Z","top":null,"folder":"/work/repo/sub","checks":[{"id":"unit","receipt":"abc","answered":true,"verdict":"proven","started_ms":1000,"wall_seconds":2.5},{"id":"lint","receipt":null,"answered":false,"verdict":"unproven","started_ms":null,"wall_seconds":null}]}"#),
    ];
    for (session, top, expected) in rows {
        let call = RunsCall { top: top.map(str::to_owned), checks: checks.clone() };
        assert_eq!(runs_line(0, "/work/repo/sub", session, &call), expected, "{session:?}");
    }
}
