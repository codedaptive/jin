use super::{render_json, CheckReport, Problem, Report, Verdict};
use crate::json::JsonValue;
use receipts::Verdict as R;

fn small() -> Report {
    Report {
        verb: "proven",
        checks: vec![CheckReport {
            id: "a".to_string(),
            kind: "test".to_string(),
            verdict: Verdict::Receipt(R::Proven),
            receipt: Some("3fa9c2e1b07d55a0".to_string()),
            ..CheckReport::default()
        }],
        problems: vec![Problem {
            file: "jin.toml".to_string(),
            line: 3,
            col: 7,
            what: "unknown key cmd".to_string(),
            fix: "use command".to_string(),
        }],
        partial: true,
        commit: Some("HEAD".to_string()),
        asked: vec![],
        notes: vec![],
    }
}

#[test]
fn reply_notes_precede_exit() {
    let r = Report { verb: "checks", notes: vec!["first".into(), "second".into()], ..Report::default() };
    assert!(render_json(&r, 0, "ccjin run", None).contains(r#""partial":false,"notes":["first","second"],"exit":0"#));
}

const CHECK_A: &str = concat!(
    r#"{"id":"a","kind":"test","level":null,"verdict":"proven","tests":null,"receipt":"3fa9c2e1b07d55a0","#,
    r#""receipt_file":null,"moved_results":null,"answered":false,"ran_seconds":null,"ran_duration":null,"failures":[],"flaky":[],"#,
    r#""gone":[],"reason":null,"missing_tool":null,"changed":[],"changed_not_known":false,"receipt_verdict":null,"platform":null,"covers":[],"#,
    r#""local":false,"in_store_only":false,"age_seconds":null,"here":false,"proof":null,"disputed":[],"owed":[],"others":[],"replaces":[],"#,
    r#""settles":[],"numbers":[],"notes":[],"caller_env":[]}"#
);

#[test]
fn one_line_in_the_contract_order_without_saved() {
    let expected = format!(
        concat!(
            r#"{{"verb":"proven","commit":"HEAD","checks":[{}],"#,
            r#""problems":[{{"file":"jin.toml","line":3,"col":7,"what":"unknown key cmd","fix":"use command"}}],"#,
            r#""partial":true,"exit":1,"next":"ccjin run a"}}"#,
            "\n"
        ),
        CHECK_A
    );
    assert_eq!(render_json(&small(), 1, "ccjin run a", None), expected);
}

#[test]
fn saved_comes_last_when_given() {
    let saved = JsonValue::Obj(vec![("runs".to_string(), JsonValue::Int(2))]);
    let text = render_json(&small(), 0, "ccjin status", Some(saved));
    assert!(text.ends_with(concat!(r#","exit":0,"next":"ccjin status","saved":{"runs":2}}"#, "\n")));
    assert_eq!(text.matches('\n').count(), 1);
}

#[test]
fn an_empty_report_has_a_null_commit_and_empty_lists() {
    let r = Report { verb: "checks", ..Report::default() };
    assert_eq!(
        render_json(&r, 0, "ccjin run", None),
        "{\"verb\":\"checks\",\"commit\":null,\"checks\":[],\"problems\":[],\"partial\":false,\"exit\":0,\"next\":\"ccjin run\"}\n"
    );
}
