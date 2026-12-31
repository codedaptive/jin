// codechi:test zut
use super::merged;

fn pairs(python: &str, pytest: &str) -> Option<Vec<(String, String)>> {
    Some(vec![("python".into(), python.into()), ("pytest".into(), pytest.into())])
}

#[test]
fn a_root_keeps_its_versions_only_while_every_run_agrees() {
    let rows = [
        ("first run known", None, pairs("3.13.1", "8.3.4"), pairs("3.13.1", "8.3.4")),
        ("first run unknown", None, None, None),
        ("later run agrees", Some(pairs("3.13.1", "8.3.4")), pairs("3.13.1", "8.3.4"), pairs("3.13.1", "8.3.4")),
        ("later python differs", Some(pairs("3.13.1", "8.3.4")), pairs("3.12.0", "8.3.4"), None),
        ("later pytest differs", Some(pairs("3.13.1", "8.3.4")), pairs("3.13.1", "8.2.0"), None),
        ("later run unknown", Some(pairs("3.13.1", "8.3.4")), None, None),
        ("known only in part stays so", Some(None), pairs("3.13.1", "8.3.4"), None),
        ("unknown then unknown", Some(None), None, None),
    ];
    for (name, kept, run, expected) in rows {
        assert_eq!(merged(kept.as_ref(), run), expected, "{name}");
    }
}
