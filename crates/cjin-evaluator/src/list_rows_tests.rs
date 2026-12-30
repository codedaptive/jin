use super::directories;
use std::io::ErrorKind::PermissionDenied;

#[test]
fn only_a_failed_open_prunes_the_whole_folder() {
    for (case, entries, expected) in [
        ("unreadable folder", Err(PermissionDenied.into()), None),
        ("empty folder", Ok(vec![]), Some(vec![])),
        ("bad entry", Ok(vec![Ok("a"), Err(PermissionDenied.into()), Ok("b")]), Some(vec!["a".into(), "b".into()])),
    ] {
        assert_eq!(directories(entries, &|| true, |name: &str| Some(name.to_owned())), expected, "{case}");
    }
}
