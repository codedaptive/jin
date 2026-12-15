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

const LEVELS: &str = "levels=['zut','zit','rit']\n[[runner]]\nname='rs'\nkind='cargo'\nroots=[{ path='a', level='zut' }, { path='b', level='zit' }, { path='c', level='rit' }]";

#[test]
fn a_root_written_as_a_table_carries_its_level() {
    let c = config_from_text(LEVELS, "jin.toml".as_ref()).unwrap();
    let levels: Vec<_> = c.runners[0].roots.iter().map(|r| (r.path.as_str(), r.level.as_deref())).collect();
    assert_eq!(levels, [("a", Some("zut")), ("b", Some("zit")), ("c", Some("rit"))]);
    let bad = config_from_text("levels=['zut']\n[[runner]]\nname='rs'\nkind='cargo'\nroots=[{ path='a', level='z ut' }]", "j.toml".as_ref());
    assert!(bad.unwrap_err().contains("one word"));
}

#[test]
fn a_root_level_must_be_a_listed_word_and_levels_are_distinct_words() {
    let root = "[[runner]]\nname='rs'\nkind='cargo'\nroots=[{ path='a', level='zut' }]";
    for (levels, needle) in [("", "levels does not list"), ("levels=['zit']\n", "levels does not list"),
        ("levels=['zut','zut']\n", "twice"), ("levels=['zut','Zit']\n", "one word")] {
        let error = config_from_text(&format!("{levels}{root}"), "jin.toml".as_ref()).unwrap_err();
        assert!(error.contains(needle) && error.starts_with("jin.toml: "), "{levels}: {error}");
    }
    assert!(config_from_text(&format!("levels=['zut']\n{root}"), "jin.toml".as_ref()).is_ok());
}

#[test]
fn zones_are_named_and_hold_distinct_plain_paths() {
    let good = "[[zone]]\nname='store'\npaths=['crates/store', 'crates/store-db/']\n[[zone]]\nname='cli'\npaths=['crates/cli']";
    let config = config_from_text(good, "jin.toml".as_ref()).unwrap();
    assert_eq!(config.zones.iter().map(|z| z.name.as_str()).collect::<Vec<_>>(), ["store", "cli"]);
    assert_eq!(config.zones[0].paths, ["crates/store", "crates/store-db/"]);
    for (text, needle) in [
        ("[[zone]]\nname='a'\npaths=[]", "holds no path"),
        ("[[zone]]\nname='a'\npaths=['x']\n[[zone]]\nname='a'\npaths=['y']", "declared twice"),
        ("[[zone]]\nname='a'\npaths=['../x']", "relative to the repository"),
        ("[[zone]]\nname='a'\npaths=['/x']", "relative to the repository"),
        ("[[zone]]\nname='a'\npaths=['x']\n[[zone]]\nname='b'\npaths=['x/y']", "belongs to one zone"),
        ("[[zone]]\nname='a'\npaths=['x', 'x']", "belongs to one zone"),
        ("[[zone]]\nname='a b'\npaths=['x']", "one word"),
    ] {
        let error = config_from_text(text, "jin.toml".as_ref()).unwrap_err();
        assert!(error.contains(needle), "{text}: {error}");
    }
    let neighbours = "[[zone]]\nname='a'\npaths=['x']\n[[zone]]\nname='b'\npaths=['xy']";
    assert!(config_from_text(neighbours, "jin.toml".as_ref()).is_ok());
}

#[test]
fn at_level_keeps_the_roots_of_that_level_and_the_levels_below_it() {
    let c = config_from_text(LEVELS, "jin.toml".as_ref()).unwrap();
    let paths = |level| at_level(&c, level).unwrap().runners[0].roots.iter().map(|r| r.path.clone()).collect::<Vec<_>>();
    assert_eq!(paths("zut"), ["a"]);
    assert_eq!(paths("zit"), ["a", "b"]);
    assert_eq!(paths("rit"), ["a", "b", "c"]);
    assert!(at_level(&c, "top").unwrap_err().contains("top is not one of the levels in jin.toml (levels: zut, zit, rit)."));
    let only_high = config_from_text("levels=['zut','zit']\n[[runner]]\nname='rs'\nkind='cargo'\nroots=[{ path='b', level='zit' }]", "j".as_ref());
    assert!(at_level(&only_high.unwrap(), "zut").unwrap_err().contains("No test root in jin.toml has level zut or a level below it."));
}

#[test]
fn at_level_refuses_a_root_with_no_level_and_names_it() {
    let c = config_from_text("levels=['zut']\n[[runner]]\nname='rs'\nkind='cargo'\nroots=['a', { path='b', level='zut' }]", "jin.toml".as_ref());
    let error = at_level(&c.unwrap(), "zut").unwrap_err();
    assert!(error.starts_with("rs:a has no level."), "{error}");
}

#[test]
fn this_repositorys_jin_toml_is_valid_with_levels_and_zones() {
    let config = config_from_text(include_str!("../../../jin.toml"), "jin.toml".as_ref()).unwrap();
    assert_eq!(config.levels, ["zut", "zit", "rit"]);
    assert!(config.zones.len() > 1);
    assert!(at_level(&config, "rit").is_ok());
}
