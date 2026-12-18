// codechi:test zut
use cjin_config::config_from_text;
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

#[test]
fn a_root_is_a_folder_alone_and_a_level_on_it_is_refused() {
    let c = config_from_text("[[runner]]\nname='rs'\nkind='cargo'\nroots=['a', 'b']", "jin.toml".as_ref()).unwrap();
    assert_eq!(c.runners[0].roots.iter().map(|r| r.path.as_str()).collect::<Vec<_>>(), ["a", "b"]);
    let leveled = "levels=['zut']\n[[runner]]\nname='rs'\nkind='cargo'\nroots=[{ path='a', level='zut' }]";
    let error = config_from_text(leveled, "jin.toml".as_ref()).unwrap_err();
    assert!(error.starts_with("jin.toml: "), "{error}");
}

#[test]
fn levels_are_distinct_words() {
    for (levels, needle) in [("levels=['zut','zut']\n", "twice"), ("levels=['zut','Zit']\n", "one word"), ("levels=['z ut']\n", "one word")] {
        let error = config_from_text(levels, "jin.toml".as_ref()).unwrap_err();
        assert!(error.contains(needle) && error.starts_with("jin.toml: "), "{levels}: {error}");
    }
    assert!(config_from_text("levels=['zut','zit']\n", "jin.toml".as_ref()).is_ok());
}

#[test]
fn zones_are_named_and_hold_distinct_plain_paths() {
    let good = "[[zone]]\nname='store'\npaths=['crates/store', 'crates/store-db/']\n[[zone]]\nname='cli'\npaths=['crates/cli']";
    let config = config_from_text(good, "jin.toml".as_ref()).unwrap();
    assert_eq!(config.zones.iter().map(|z| z.name.as_str()).collect::<Vec<_>>(), ["store", "cli"]);
    assert_eq!(config.zones[0].paths, ["crates/store", "crates/store-db"], "a zone path is kept as normal_path writes it");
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
    for (text, needle) in [
        ("[[zone]]\nname='a'\npaths=['./x']\n[[zone]]\nname='b'\npaths=['x/']", "belongs to one zone"),
        ("[[zone]]\nname='a'\npaths=['x']\n[[zone]]\nname='b'\npaths=['x//y']", "belongs to one zone"),
        ("[[zone]]\nname='a'\npaths=['x/./y', 'x/y']", "belongs to one zone"),
        ("[[zone]]\nname='a'\npaths=['.']", "relative to the repository"),
        ("[[zone]]\nname='a'\npaths=['x/../y']", "relative to the repository"),
    ] {
        let error = config_from_text(text, "jin.toml".as_ref()).unwrap_err();
        assert!(error.contains(needle), "paths are compared as normal_path writes them: {text}: {error}");
    }
    let written = config_from_text("[[zone]]\nname='a'\npaths=['./x/']", "jin.toml".as_ref()).unwrap();
    assert_eq!(written.zones[0].paths, ["x"]);
    let neighbours = "[[zone]]\nname='a'\npaths=['x']\n[[zone]]\nname='b'\npaths=['xy']";
    assert!(config_from_text(neighbours, "jin.toml".as_ref()).is_ok());
}

#[test]
fn zones_are_shared_only_when_declared() {
    for (field, expected) in [
        ("shared = true", Ok(true)),
        ("shared = false", Ok(false)),
        ("sharde = true", Err("sharde")),
    ] {
        let text = format!(
            "levels=['zut','zit']\n[[zone]]\nname='s'\npaths=['common','lib']\n{field}\n[[zone]]\nname='a'\npaths=['app']"
        );
        let result = config_from_text(&text, "jin.toml".as_ref());
        match expected {
            Ok(shared) => {
                let config = result.expect(field);
                assert_eq!(config.is_shared("s"), shared, "{field}");
                assert!(!config.is_shared("a"), "{field}");
                assert_eq!(config.zones.iter().map(|z| z.name.as_str()).collect::<Vec<_>>(), ["s", "a"], "{field}");
                assert_eq!(config.zones[0].paths, ["common", "lib"], "{field}");
                assert_eq!(config.zones[1].paths, ["app"], "{field}");
            }
            Err(key) => {
                let error = result.expect_err(field);
                assert!(error.contains(key), "{field}: {error}");
            }
        }
    }
}

#[test]
fn this_repositorys_jin_toml_files_are_valid_with_levels_and_zones() {
    let config = config_from_text(include_str!("../../../jin.toml"), "jin.toml".as_ref()).unwrap();
    assert_eq!(config.levels, ["zut", "zit", "rit"]);
    assert!(config.zones.len() > 1);
    let acceptance = config_from_text(include_str!("../../cjin-acceptance/jin.toml"), "jin.toml".as_ref()).unwrap();
    assert_eq!(acceptance.levels, ["zut", "zit", "rit"]);
}
