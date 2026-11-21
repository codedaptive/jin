use std::ffi::OsString;

use crate::kept_env::kept_env;

fn pairs(list: &[(&str, &str)]) -> Vec<(OsString, OsString)> {
    list.iter().map(|(name, value)| (name.into(), value.into())).collect()
}

#[test]
fn kept_env_keeps_only_listed_inherited_variables() {
    let inherited = [("PATH", "/bin"), ("SECRET", "s"), ("LANG", "C")];
    for (name, keep, expected) in [
        ("listed kept in inherited order", vec!["LANG", "PATH"], vec![("PATH", "/bin"), ("LANG", "C")]),
        ("unlisted dropped", vec!["PATH"], vec![("PATH", "/bin")]),
        ("listed but absent is absent", vec!["PATH", "NOT_SET"], vec![("PATH", "/bin")]),
        ("empty list keeps nothing", vec![], vec![]),
    ] {
        let keep: Vec<OsString> = keep.into_iter().map(OsString::from).collect();
        assert_eq!(kept_env(&keep, pairs(&inherited)), pairs(&expected), "{name}");
    }
}
