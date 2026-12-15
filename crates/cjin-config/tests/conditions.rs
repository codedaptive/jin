use cjin_config::{at_level, config_from_text};
#[test]
fn accepts_known_kinds_with_defaults() {
    let c = config_from_text("[[runner]]\nname='rs'\nkind='cargo'\n[[runner]]\nname='py'\nkind='pytest'", "jin.toml".as_ref())
        .unwrap();
    assert_eq!(c.runners.len(), 2);
    assert!(c.feedback.recommendations);
}
#[test]
fn rejects_old_unknown_and_malformed_config() {
    for text in ["[[check]]", "[[runner]]\nname='x'\nkind='shell'", "unknown=1", "["] {
        assert!(config_from_text(text, "local.toml".as_ref()).unwrap_err().contains("local.toml"));
    }
}

const LEVELS: &str = "[[runner]]\nname='rs'\nkind='cargo'\nroots=[{ path='a', level='zut' }, { path='b', level='zit' }]";

#[test]
fn a_root_written_as_a_table_carries_its_level() {
    let c = config_from_text(LEVELS, "jin.toml".as_ref()).unwrap();
    let levels: Vec<_> = c.runners[0].roots.iter().map(|r| (r.path.as_str(), r.level.as_deref())).collect();
    assert_eq!(levels, [("a", Some("zut")), ("b", Some("zit"))]);
    let bad = config_from_text("[[runner]]\nname='rs'\nkind='cargo'\nroots=[{ path='a', level='z ut' }]", "j.toml".as_ref());
    assert!(bad.unwrap_err().contains("one word"));
}

#[test]
fn at_level_keeps_only_the_roots_of_that_level() {
    let c = config_from_text(LEVELS, "jin.toml".as_ref()).unwrap();
    let kept = at_level(&c, "zit").unwrap();
    assert_eq!(kept.runners[0].roots.iter().map(|r| r.path.as_str()).collect::<Vec<_>>(), ["b"]);
    assert!(at_level(&c, "top").unwrap_err().contains("No test root in jin.toml has level top."));
}

#[test]
fn at_level_refuses_a_root_with_no_level_and_names_it() {
    let c = config_from_text("[[runner]]\nname='rs'\nkind='cargo'\nroots=['a', { path='b', level='zut' }]", "jin.toml".as_ref());
    let error = at_level(&c.unwrap(), "zut").unwrap_err();
    assert!(error.starts_with("rs:a has no level."), "{error}");
}
