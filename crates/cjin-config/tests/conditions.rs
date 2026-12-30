// codechi:test zut
use cjin_cases::ToolFault;
use cjin_config::{config_from_table, settings_from_named, PlaceRead};

fn bad_config_cause(error: &str) -> String {
    assert_eq!(ToolFault::from_text(error).unwrap().reason, "bad-config", "{error}");
    ToolFault::cause(error).unwrap()
}

#[test]
fn accepts_known_kinds_with_defaults() {
    let c = config_from_table(
        "[[runner]]\nname='rs'\nkind='cargo'\n[[runner]]\nname='py'\nkind='pytest'".parse().unwrap(),
        "jin.toml".as_ref(),
    ).unwrap();
    assert_eq!(c.runners.len(), 2);
    assert!(c.feedback.recommendations);
}
macro_rules! runner_name_rows {
    ($( $test:ident: $text:literal => $error:expr, $names:expr ),+ $(,)?) => {
        $(
            #[test]
            fn $test() {
                let result = config_from_table($text.parse().unwrap(), "jin.toml".as_ref());
                let expected: Option<(&str, &str)> = $error;
                match expected {
                    Some((name, reason)) => {
                        assert!(result.is_err(), "accepted {}", $text);
                        let error = bad_config_cause(&result.unwrap_err());
                        assert!(error.starts_with("jin.toml: [[runner]] name: "), "{error}");
                        assert!(error.contains(name), "{error}");
                        assert!(error.contains(reason), "{error}");
                    }
                    None => {
                        let config = result.unwrap();
                        let names: &[&str] = &$names;
                        assert_eq!(config.runners.iter().map(|runner| runner.name.as_str()).collect::<Vec<_>>().as_slice(), names);
                    }
                }
            }
        )+
    };
}

runner_name_rows! {
    runner_name_empty: "[[runner]]\nname=''\nkind='cargo'" => Some(("\"\"", "one word")), [],
    runner_name_whitespace: "[[runner]]\nname='   '\nkind='pytest'" => Some(("\"   \"", "one word")), [],
    runner_name_embedded_whitespace: "[[runner]]\nname='py test'\nkind='pytest'" => Some(("\"py test\"", "one word")), [],
    runner_name_colon: "[[runner]]\nname='py:x'\nkind='pytest'" => Some(("\"py:x\"", "holds ':'")), [],
    runner_name_duplicate: "[[runner]]\nname='rs'\nkind='cargo'\n[[runner]]\nname='rs'\nkind='swift'" => Some(("\"rs\"", "declared twice")), [],
    runner_name_other_kind_is_legal: "[[runner]]\nname='swift'\nkind='cargo'\n[[runner]]\nname='cargo'\nkind='swift'" => None, ["swift", "cargo"],
}

macro_rules! caller_env_rows {
    ($( $test:ident: $text:literal => $expected:expr ),+ $(,)?) => {
        $(
            #[test]
            fn $test() {
                let config = config_from_table($text.parse().unwrap(), "jin.toml".as_ref()).unwrap();
                assert_eq!(config.caller_env, $expected);
            }
        )+
    };
}

caller_env_rows! {
    caller_env_defaults_empty: "" => Vec::<String>::new(),
    caller_env_keeps_listed_names: "caller_env=['FEATURE','SSH_AUTH_SOCK']" => ["FEATURE", "SSH_AUTH_SOCK"],
    caller_env_keeps_build_only_names: "caller_env=['CARGO_TARGET_DIR','RUSTC_WRAPPER','RUSTFLAGS']" => ["CARGO_TARGET_DIR", "RUSTC_WRAPPER", "RUSTFLAGS"],
}

macro_rules! caller_env_refused_rows {
    ($( $test:ident: $name:literal ),+ $(,)?) => {
        $(
            #[test]
            fn $test() {
                let result = config_from_table(format!("caller_env=['{}']", $name).parse().unwrap(), "jin.toml".as_ref());
                assert!(result.is_err(), "{} was accepted", $name);
                let error = bad_config_cause(&result.unwrap_err());
                assert!(error.starts_with("jin.toml: caller_env: "), "{error}");
                assert!(error.contains($name), "{error}");
            }
        )+
    };
}

caller_env_refused_rows! {
    caller_env_refuses_tmpdir: "TMPDIR",
    caller_env_refuses_lowercase_tmpdir: "tmpdir",
    caller_env_refuses_home: "HOME",
    caller_env_refuses_xdg_cache_home: "XDG_CACHE_HOME",
    caller_env_refuses_lang: "LANG",
    caller_env_refuses_tz: "TZ",
    caller_env_refuses_jin_tools: "JIN_TOOLS",
    caller_env_refuses_lc_all: "LC_ALL",
    caller_env_refuses_pythondontwritebytecode: "PYTHONDONTWRITEBYTECODE",
    caller_env_refuses_pythonpycacheprefix: "PYTHONPYCACHEPREFIX",
    caller_env_refuses_userprofile: "USERPROFILE",
    caller_env_refuses_equals_sign: "A=B",
}

#[test]
fn rejects_old_unknown_and_malformed_config() {
    for text in ["[[runner]]\nname='x'\nkind='shell'", "unknown=1", "["] {
        let error = settings_from_named(PlaceRead::Text(text.into()), "local.toml".as_ref()).unwrap_err();
        assert!(bad_config_cause(&error).starts_with("local.toml: "), "{text}: {error}");
    }
    for text in ["[[check]]", "  [[check]]\nname='old'"] {
        let error = settings_from_named(PlaceRead::Text(text.into()), "local.toml".as_ref()).unwrap_err();
        assert!(error.starts_with("4:"), "{text}: {error}");
        let fault = ToolFault::from_text(&error).unwrap();
        assert_eq!(fault.reason, "old-config", "{text}");
        let cause = ToolFault::cause(&error).unwrap();
        assert!(cause.starts_with("local.toml"), "{text}: {cause}");
        assert!(cause.contains("git mv local.toml local1.toml"), "{text}: {cause}");
        assert!(fault.slower_path.starts_with("git mv local.toml local1.toml,"), "{text}: {error}");
        let after_init = fault.slower_path.split_once("cjin init").expect(&error).1;
        assert!(after_init.contains("zones"), "{text}: {error}");
    }
}

#[test]
fn a_root_is_a_folder_alone_and_a_level_on_it_is_refused() {
    let c = config_from_table("[[runner]]\nname='rs'\nkind='cargo'\nroots=['a', 'b']".parse().unwrap(), "jin.toml".as_ref()).unwrap();
    assert_eq!(c.runners[0].roots.iter().map(|r| r.path.as_str()).collect::<Vec<_>>(), ["a", "b"]);
    let leveled = "levels=['zut']\n[[runner]]\nname='rs'\nkind='cargo'\nroots=[{ path='a', level='zut' }]";
    let error = config_from_table(leveled.parse().unwrap(), "jin.toml".as_ref()).unwrap_err();
    assert!(bad_config_cause(&error).starts_with("jin.toml: "), "{error}");
}

#[test]
fn levels_are_distinct_words() {
    for (levels, needle) in [("levels=['zut','zut']\n", "twice"), ("levels=['zut','Zit']\n", "one word"), ("levels=['z ut']\n", "one word")] {
        let error = config_from_table(levels.parse().unwrap(), "jin.toml".as_ref()).unwrap_err();
        let cause = bad_config_cause(&error);
        assert!(cause.contains(needle) && cause.starts_with("jin.toml: "), "{levels}: {cause}");
    }
    assert!(config_from_table("levels=['zut','zit']\n".parse().unwrap(), "jin.toml".as_ref()).is_ok());
}

#[test]
fn zones_are_named_and_hold_distinct_plain_paths() {
    let good = "[[zone]]\nname='store'\npaths=['crates/store', 'crates/store-db/']\n[[zone]]\nname='cli'\npaths=['crates/cli']";
    let config = config_from_table(good.parse().unwrap(), "jin.toml".as_ref()).unwrap();
    assert_eq!(config.zones.iter().map(|z| z.name.as_str()).collect::<Vec<_>>(), ["store", "cli"]);
    assert_eq!(config.zones[0].paths, ["crates/store", "crates/store-db"], "a zone path is kept as normal_path writes it");
    assert_eq!(config.zones.iter().map(|z| z.shared).collect::<Vec<_>>(), [false, false]);
    let shared = config_from_table(
        "[[zone]]\nname='kit'\npaths=['kit']\nshared=true\n[[zone]]\nname='app'\npaths=['app']".parse().unwrap(),
        "jin.toml".as_ref(),
    ).unwrap();
    assert_eq!(shared.zones.iter().map(|z| z.shared).collect::<Vec<_>>(), [true, false]);
    for (text, needle) in [
        ("[[zone]]\nname='a'\npaths=[]", "holds no path"),
        ("[[zone]]\nname='a'\npaths=['x']\n[[zone]]\nname='a'\npaths=['y']", "declared twice"),
        ("[[zone]]\nname='a'\npaths=['../x']", "relative to the repository"),
        ("[[zone]]\nname='a'\npaths=['/x']", "relative to the repository"),
        ("[[zone]]\nname='a'\npaths=['x']\n[[zone]]\nname='b'\npaths=['x/y']", "belongs to one zone"),
        ("[[zone]]\nname='a'\npaths=['x', 'x']", "belongs to one zone"),
        ("[[zone]]\nname='a b'\npaths=['x']", "one word"),
    ] {
        let error = config_from_table(text.parse().unwrap(), "jin.toml".as_ref()).unwrap_err();
        assert!(bad_config_cause(&error).contains(needle), "{text}: {error}");
    }
    for (text, needle) in [
        ("[[zone]]\nname='a'\npaths=['./x']\n[[zone]]\nname='b'\npaths=['x/']", "belongs to one zone"),
        ("[[zone]]\nname='a'\npaths=['x']\n[[zone]]\nname='b'\npaths=['x//y']", "belongs to one zone"),
        ("[[zone]]\nname='a'\npaths=['x/./y', 'x/y']", "belongs to one zone"),
        ("[[zone]]\nname='a'\npaths=['.']", "relative to the repository"),
        ("[[zone]]\nname='a'\npaths=['x/../y']", "relative to the repository"),
    ] {
        let error = config_from_table(text.parse().unwrap(), "jin.toml".as_ref()).unwrap_err();
        assert!(bad_config_cause(&error).contains(needle), "paths are compared as normal_path writes them: {text}: {error}");
    }
    let written = config_from_table("[[zone]]\nname='a'\npaths=['./x/']".parse().unwrap(), "jin.toml".as_ref()).unwrap();
    assert_eq!(written.zones[0].paths, ["x"]);
    let neighbours = "[[zone]]\nname='a'\npaths=['x']\n[[zone]]\nname='b'\npaths=['xy']";
    assert!(config_from_table(neighbours.parse().unwrap(), "jin.toml".as_ref()).is_ok());
}

#[test]
fn this_repositorys_jin_toml_files_are_valid_with_levels_and_zones() {
    let config = settings_from_named(PlaceRead::Text(include_str!("../../../jin.toml").into()), "jin.toml".as_ref()).unwrap();
    assert_eq!(config.levels, ["zut", "zit", "rit", "validation"]);
    assert!(config.zones.len() > 1);
    let acceptance = settings_from_named(
        PlaceRead::Text(include_str!("../../cjin-acceptance/jin.toml").into()),
        "jin.toml".as_ref(),
    ).unwrap();
    assert_eq!(acceptance.levels, ["zut", "zit", "rit"]);
}

#[test]
fn limits_are_read_with_defaults_and_refused_by_key() {
    for (text, test, build) in [
        ("[limits]\ntest = \"1m\"\nbuild = \"20m\"", 60, 1200),
        ("[limits]\ntest = \"5m\"", 300, 360),
        ("[limits]\nbuild = \"12m\"", 30, 720),
        ("", 30, 360),
        ("[limits]", 30, 360),
        ("[limits]\ntest = \"150s\"", 150, 360),
        ("[limits]\ntest = \"1h30m\"", 5400, 360),
    ] {
        let config = config_from_table(text.parse().unwrap(), "jin.toml".as_ref()).unwrap_or_else(|error| panic!("{text:?}: {error}"));
        assert_eq!(config.limits.test, std::time::Duration::from_secs(test), "{text:?}");
        assert_eq!(config.limits.build, std::time::Duration::from_secs(build), "{text:?}");
    }
    for (text, prefix) in [
        ("[limits]\ntest = \"0s\"", "jin.toml: [limits] test: "),
        ("[limits]\nbuild = \"0s\"", "jin.toml: [limits] build: "),
        ("[limits]\ntest = \"5x\"", "jin.toml: [limits] test: "),
        ("[limits]\nbuild = \"1.5m\"", "jin.toml: [limits] build: "),
        ("[limits]\ntest = \"\"", "jin.toml: [limits] test: "),
        ("[limits]\ntest = 30", "jin.toml: [limits] test: "),
        ("[limits]\ntset = \"1m\"", "jin.toml: [limits] tset: "),
    ] {
        let error = config_from_table(text.parse().unwrap(), "jin.toml".as_ref()).unwrap_err();
        assert!(bad_config_cause(&error).starts_with(prefix), "{text:?}: {error}");
    }
}
