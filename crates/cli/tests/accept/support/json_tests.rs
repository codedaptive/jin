use super::Json;

fn sample() -> Json {
    Json::Obj(vec![
        ("outcome".into(), Json::Obj(vec![("verdict".into(), Json::Str("failed".into())), ("code".into(), Json::Num(101.0))])),
        ("log".into(), Json::Obj(vec![("hash".into(), Json::Str("ab12".into())), ("chars".into(), Json::Num(42.0))])),
        ("tests".into(), Json::Arr(vec![Json::Str("t_fail".into()), Json::Bool(true), Json::Null])),
    ])
}

#[test]
fn get_finds_a_member_and_misses_others() {
    let json = sample();
    assert_eq!(json.get("log").and_then(|l| l.get("chars")), Some(&Json::Num(42.0)));
    assert_eq!(json.get("nope"), None);
    assert_eq!(Json::Num(1.0).get("log"), None);
}

#[test]
fn as_f64_and_as_str_take_only_their_kind() {
    assert_eq!(Json::Num(2.5).as_f64(), Some(2.5));
    assert_eq!(Json::Str("x".into()).as_f64(), None);
    assert_eq!(Json::Str("x".into()).as_str(), Some("x"));
    assert_eq!(Json::Null.as_str(), None);
}

#[test]
fn strings_lists_every_string_value_but_no_member_name() {
    assert_eq!(sample().strings(), ["failed", "ab12", "t_fail"]);
    assert_eq!(Json::Str("one".into()).strings(), ["one"]);
}

#[test]
fn numbers_lists_every_number() {
    assert_eq!(sample().numbers(), [101.0, 42.0]);
    assert!(Json::Null.numbers().is_empty());
}
