// codechi:test rit
use super::*;

#[test]
fn an_unannounced_child_keeps_the_result_and_observed_inputs() {
    let mut trace = report();
    trace.unseen.push("/opt/tool/bin/helper (NotInjected)".into());
    let (result, faults) = run(Path::new("."), trace, &["Cargo.toml"], Default::default(), |eval, cmd| {
        cmd.rows.push(eval.now(WT, "Cargo.toml"));
    }).unwrap();
    assert_eq!(result.outcome, "pass");
    assert!(!result.group.iter().any(|(_, _, rows)| rows.iter().any(|r| r.kind == WT && r.name == "Cargo.toml")));
    let [message] = faults.as_slice() else { panic!("{faults:?}") };
    assert!(message.contains("helper (NotInjected)") && message.contains("did not announce"));
    assert!(result.rows.iter().any(|r| r.name == "Cargo.toml" && r.kind == WT));
}
