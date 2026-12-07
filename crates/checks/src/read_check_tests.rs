use std::collections::BTreeMap;

use toml::de::DeTable;

use crate::read_check::read_check;
use crate::value_error::ValueError;
use crate::{Check, CheckFile, Cover, Kind};

/// Reads the first `[[check]]` table of `text`, as the file `path`.
fn read(path: &str, text: &str, in_repo: &dyn Fn(&str) -> bool) -> Result<Check, Vec<ValueError>> {
    let file = CheckFile { path: path.to_string(), text: text.to_string() };
    let doc = DeTable::parse(text).unwrap();
    let item = &doc.get_ref().get("check").unwrap().get_ref().as_array().unwrap()[0];
    read_check(item.get_ref().as_table().unwrap(), item.span().start, &file, in_repo)
}

fn never(_: &str) -> bool {
    false
}

fn always(_: &str) -> bool {
    true
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

/// The check `[[check]] id = "a" run = "cargo test"` gives in `jin.toml`, with every default.
fn minimal() -> Check {
    Check {
        line: 2,
        col: 6,
        runner: Some("cargo".to_string()),
        ..Check::new(
            "a".to_string(),
            "jin.toml".to_string(),
            strings(&["cargo", "test"]),
            Kind::Test,
            Cover::Repository,
        )
    }
}

const MINIMAL: &str = "[[check]]\nid = \"a\"\nrun = \"cargo test\"\n";

#[test]
fn a_minimal_check_takes_every_default_and_an_empty_ignore() {
    assert_eq!(read("jin.toml", MINIMAL, &never), Ok(minimal()));
}

#[test]
fn the_spec_example_in_a_nested_file_resolves_its_paths_from_that_folder() {
    let text = "[[check]]\n\
        id        = \"notes-integration\"\n\
        run       = \"scripts/itest.sh\"\n\
        runner    = \"junit\"\n\
        results   = \"out/itest.xml\"\n\
        tools     = [\"docker\"]\n\
        platforms = [\"macos-arm64\", \"linux-x86_64\"]\n\
        level     = \"integration\"\n";
    let in_repo = |p: &str| p == "notes/scripts/itest.sh";
    let expected = Check {
        id: "notes-integration".to_string(),
        file: "notes/jin.toml".to_string(),
        line: 2,
        col: 13,
        run: strings(&["scripts/itest.sh"]),
        runner: Some("junit".to_string()),
        starts: Some("notes/scripts/itest.sh".to_string()),
        results: Some("notes/out/itest.xml".to_string()),
        tools: strings(&["docker"]),
        platforms: strings(&["macos-arm64", "linux-x86_64"]),
        level: Some("integration".to_string()),
        ..minimal()
    };
    assert_eq!(read("notes/jin.toml", text, &in_repo), Ok(expected));
}

#[test]
fn every_field_is_read_and_kept() {
    let text = "[[check]]\n\
        id = \"search-unit\"\n\
        run = [\"pytest\", \"search/tests\"]\n\
        kind = \"command\"\n\
        runner = \"pytest\"\n\
        covers = [\"search/\", \"store/schema/\"]\n\
        also = [\"fixtures/queries/\"]\n\
        outside = [\"../sibling\", \"/opt/sdk\"]\n\
        ignore = [\"Cargo.lock\"]\n\
        env = { SEARCH_BACKEND = \"sqlite\", A = \"1\" }\n\
        tools = [\"python3\"]\n\
        platforms = [\"linux-x86_64\"]\n\
        level = \"unit\"\n\
        fresh = true\n\
        flaky_ok = true\n\
        limit = \"10m\"\n\
        parallel = true\n\
        results = \"out/r.xml\"\n\
        broken_when = [\"connection refused\"]\n";
    let expected = Check {
        id: "search-unit".to_string(),
        run: strings(&["pytest", "search/tests"]),
        kind: Kind::Command,
        runner: Some("pytest".to_string()),
        cover: Cover::Paths(strings(&["search", "store/schema"])),
        also: strings(&["fixtures/queries"]),
        outside: strings(&["../sibling", "/opt/sdk"]),
        ignore: strings(&["Cargo.lock"]),
        env: BTreeMap::from([
            ("A".to_string(), "1".to_string()),
            ("SEARCH_BACKEND".to_string(), "sqlite".to_string()),
        ]),
        tools: strings(&["python3"]),
        platforms: strings(&["linux-x86_64"]),
        level: Some("unit".to_string()),
        fresh: Some(true),
        flaky_ok: true,
        limit_secs: Some(600),
        parallel: true,
        results: Some("out/r.xml".to_string()),
        broken_when: strings(&["connection refused"]),
        ..minimal()
    };
    assert_eq!(read("jin.toml", text, &always), Ok(expected));
}

#[test]
fn missing_id_and_run_are_errors_at_the_table_start() {
    let expected = vec![
        ValueError { at: 0, what: "the check has no id".to_string(), fix: "add id = ...".to_string() },
        ValueError { at: 0, what: "the check has no run".to_string(), fix: "add run = ...".to_string() },
    ];
    assert_eq!(read("jin.toml", "[[check]]\nkind = \"test\"\n", &never), Err(expected));
}

#[test]
fn a_test_check_whose_runner_cannot_be_worked_out_is_an_error_at_its_run() {
    // `[[check]]\n` and `id = "a"\n` are 19 bytes; `run = ` brings the value to 25.
    let text = "[[check]]\nid = \"a\"\nrun = \"scripts/x.sh\"\n";
    let expected = ValueError {
        at: 25,
        what: "the runner of this test check cannot be worked out from its command".to_string(),
        fix: "name the runner, or make the check a command".to_string(),
    };
    assert_eq!(read("jin.toml", text, &never), Err(vec![expected]));
}

#[test]
fn a_command_check_or_a_named_runner_needs_no_worked_out_runner() {
    let command = "[[check]]\nid = \"a\"\nrun = \"scripts/x.sh\"\nkind = \"command\"\n";
    assert_eq!(read("jin.toml", command, &never).map(|c| c.runner), Ok(None));
    let named = "[[check]]\nid = \"a\"\nrun = \"scripts/x.sh\"\nrunner = \"tap\"\n";
    assert_eq!(read("jin.toml", named, &never).map(|c| c.runner), Ok(Some("tap".to_string())));
}

#[test]
fn every_problem_of_the_table_is_reported_not_the_first_only() {
    let text = "[[check]]\nid = \".x\"\nrun = \"ls *\"\nkind = \"unit\"\nlimit = \"soon\"\nbogus = 1\n";
    let mut whats: Vec<String> = read("jin.toml", text, &never).unwrap_err().into_iter().map(|e| e.what).collect();
    whats.sort();
    let expected = strings(&[
        "limit is not a time",
        "the command uses `*`, which needs a shell",
        "the id is not a folder name",
        "unknown field `bogus`",
        "unknown kind `unit`",
    ]);
    assert_eq!(whats, expected);
}

#[test]
fn an_unknown_field_lists_the_fields_of_a_check() {
    // `[[check]]\n` (10) + `id = "a"\n` (9) + `run = "cargo test"\n` (19): the unknown key starts at 38.
    let rows = [
        ("colour", "[[check]]\nid = \"a\"\nrun = \"cargo test\"\ncolour = \"red\"\n"),
        ("signed", "[[check]]\nid = \"a\"\nrun = \"cargo test\"\nsigned = true\n"),
    ];
    for (key, text) in rows {
        let expected = ValueError {
            at: 38,
            what: format!("unknown field `{key}`"),
            fix: "remove it, or use one of: id, run, kind, runner, covers, package, also, outside, ignore, env, tools, \
                  platforms, level, fresh, flaky_ok, limit, idle, parallel, results, broken_when, numbers"
                .to_string(),
        };
        assert_eq!(read("jin.toml", text, &never), Err(vec![expected]), "key {key}");
    }
}

#[test]
fn the_started_script_is_kept_whatever_the_check_covers() {
    let text = "[[check]]\nid = \"a\"\nrun = \"tools/check.sh\"\nkind = \"command\"\ncovers = [\"src\"]\n";
    let check = read("jin.toml", text, &always).unwrap();
    assert_eq!(check.cover, Cover::Paths(strings(&["src"])));
    assert_eq!(check.starts, Some("tools/check.sh".to_string()));
}

#[test]
fn a_results_path_must_stay_in_the_repository() {
    // `[[check]]\n` (10) + `id = "a"\n` (9) + `run = "cargo test"\n` (19) + `results = ` (10): the value is at 48.
    let text = "[[check]]\nid = \"a\"\nrun = \"cargo test\"\nresults = \"../out.xml\"\n";
    let expected = ValueError {
        at: 48,
        what: "the path leaves the repository".to_string(),
        fix: "name a path inside the repository, or list it in outside".to_string(),
    };
    assert_eq!(read("jin.toml", text, &never), Err(vec![expected]));
}

#[test]
fn a_measure_is_fresh_unless_the_file_says_and_a_test_is_not() {
    let measure = "[[check]]\nid = \"a\"\nrun = \"bench.sh\"\nkind = \"measure\"\nnumbers = { qps = {} }\n";
    assert_eq!(read("jin.toml", measure, &never).map(|c| c.fresh), Ok(Some(true)));
    assert_eq!(read("jin.toml", MINIMAL, &never).map(|c| c.fresh), Ok(None));
}

#[test]
fn a_measure_with_no_numbers_is_an_error_at_its_kind() {
    // `[[check]]\n` (10) + `id = "a"\n` (9) + `run = "bench.sh"\n` (17) + `kind = ` (7): the value is at 43.
    let text = "[[check]]\nid = \"a\"\nrun = \"bench.sh\"\nkind = \"measure\"\n";
    let expected = ValueError {
        at: 43,
        what: "a measure names no numbers".to_string(),
        fix: "add numbers = { <name> = {} }, with min or max for a limit".to_string(),
    };
    assert_eq!(read("jin.toml", text, &never), Err(vec![expected]));
}

#[test]
fn flaky_ok_is_read_as_true_or_false_and_defaults_to_false() {
    let rows = [
        ("absent", MINIMAL.to_string(), false),
        ("false", format!("{MINIMAL}flaky_ok = false\n"), false),
        ("true", format!("{MINIMAL}flaky_ok = true\n"), true),
    ];
    for (label, text, flaky_ok) in rows {
        assert_eq!(read("jin.toml", &text, &never), Ok(Check { flaky_ok, ..minimal() }), "{label}");
    }
}

#[test]
fn idle_is_read_in_seconds_and_is_600_when_unset() {
    let rows = [
        ("absent", MINIMAL.to_string(), 600),
        ("90", format!("{MINIMAL}idle = 90\n"), 90),
        ("\"90s\"", format!("{MINIMAL}idle = \"90s\"\n"), 90),
        ("\"15m\"", format!("{MINIMAL}idle = \"15m\"\n"), 900),
        ("\"2h\"", format!("{MINIMAL}idle = \"2h\"\n"), 7200),
    ];
    for (label, text, idle_secs) in rows {
        assert_eq!(read("jin.toml", &text, &never), Ok(Check { idle_secs, ..minimal() }), "idle = {label}");
    }
}

#[test]
fn an_idle_that_is_not_a_time_is_an_error_at_its_value() {
    // MINIMAL (38) + `idle = ` (7): the value is at 45.
    let text = format!("{MINIMAL}idle = 0\n");
    let expected = ValueError {
        at: 45,
        what: "idle is not a time".to_string(),
        fix: "write seconds, or a time such as \"90s\", \"10m\" or \"2h\"".to_string(),
    };
    assert_eq!(read("jin.toml", &text, &never), Err(vec![expected]));
}

#[test]
fn a_flaky_ok_that_is_not_true_or_false_is_an_error_at_its_value() {
    // MINIMAL (38) + `flaky_ok = ` (11): the value is at 49.
    for value in ["\"yes\"", "1"] {
        let text = format!("{MINIMAL}flaky_ok = {value}\n");
        let expected = ValueError {
            at: 49,
            what: "`flaky_ok` is not true or false".into(),
            fix: "write flaky_ok = true or flaky_ok = false".into(),
        };
        assert_eq!(read("jin.toml", &text, &never), Err(vec![expected]), "value {value}");
    }
}
