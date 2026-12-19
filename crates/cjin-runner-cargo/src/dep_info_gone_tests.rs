// codechi:test zut
use super::*;

#[test]
fn dep_info_gone_reports_the_known_reason_or_missing_path() {
    for (case, unknown, present, expected) in [
        ("known reason", Some("prior.d"), false, Some("prior.d")),
        ("all present", None, true, None),
        ("second missing", None, false, Some("suite.d")),
    ] {
        let build = CargoBuild {
            unknown: unknown.map(String::from),
            binaries: [("lib".into(), "unit".into()), ("test".into(), "suite.exe".into())].into(),
            ..CargoBuild::default()
        };
        let why = dep_info_gone(&build, |path| path == Path::new("unit.d") || present);
        match expected {
            Some(token) => assert!(why.as_deref().is_some_and(|s| s.contains(token)), "{case}: {why:?}"),
            None => assert_eq!(why, None, "{case}"),
        }
    }
}
