use super::caller_env_now::caller_env_now;
use std::collections::BTreeMap;
use std::ffi::OsString;

type Values = BTreeMap<String, Option<String>>;

fn fake(name: &str) -> Option<OsString> {
    match name {
        "CI" => Some("cargo-ci".into()),
        "EMPTY" => Some(OsString::new()),
        _ => None,
    }
}

#[test]
fn caller_env_now_hashes_each_named_value_and_keeps_unset_as_none() {
    let names = |list: &[&str]| list.iter().map(|name| name.to_string()).collect::<Vec<_>>();
    let rows: Vec<(&str, Vec<String>, Values)> = vec![
        ("a set value", names(&["CI"]), [("CI".to_string(), Some("d009fb1ae9d18278".to_string()))].into()),
        ("a set empty value", names(&["EMPTY"]), [("EMPTY".to_string(), Some("e3b0c44298fc1c14".to_string()))].into()),
        ("an unset name", names(&["UNSET"]), [("UNSET".to_string(), None)].into()),
        ("no names", Vec::new(), BTreeMap::new()),
    ];
    let mut failures = Vec::new();
    for (case, list, expected) in rows {
        let got = caller_env_now(&list, fake);
        if got != expected {
            failures.push(format!("{case}: got {got:?}, expected {expected:?}"));
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
    let both = caller_env_now(&names(&["EMPTY", "UNSET"]), fake);
    assert_ne!(both["EMPTY"], both["UNSET"], "unset must differ from set and empty");
}
