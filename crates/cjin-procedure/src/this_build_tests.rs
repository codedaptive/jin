// codechi:test zut
use super::this_build;
use cjin_store::Observation;

#[test]
fn this_build_only_when_the_answered_result_came_from_the_running_build() {
    let running = "cjin 2.0.15 (exe-0123)";
    let made = |id: &str, cjin: Option<&str>| Observation { id: id.into(), outcome: "fail".into(), cjin: cjin.map(str::to_string) };
    for (what, seen, result_id, running, expected) in [
        ("same build", vec![made("1", Some(running))], "1", running, true),
        ("another build", vec![made("1", Some("cjin 2.0.15 (exe-4567)"))], "1", running, false),
        ("no build recorded", vec![made("1", None)], "1", running, false),
        ("the answered result is another build's", vec![made("1", Some(running)), made("2", Some("cjin 2.0.14 (4f2a9c1)"))], "2", running, false),
        ("the answered result is this build's", vec![made("1", Some("cjin 2.0.14 (4f2a9c1)")), made("2", Some(running))], "2", running, true),
        ("unread under unread", vec![made("1", Some("cjin 2.0.15 (unread)"))], "1", "cjin 2.0.15 (unread)", false),
        ("result not seen", vec![made("1", Some(running))], "9", running, false),
    ] {
        let seen: Vec<&Observation> = seen.iter().collect();
        assert_eq!(this_build(result_id, &seen, running), expected, "{what}");
    }
}
