use crate::read_check::read_check_tests::{never, read, strings, MINIMAL};
use crate::value_error::ValueError;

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
            fix: "remove it, or use one of: id, run, kind, runner, covers, package, also, outside, ignore, env, \
                  caller_env, tools, platforms, level, fresh, flaky_ok, limit, idle, parallel, results, \
                  broken_when, numbers"
                .to_string(),
        };
        assert_eq!(read("jin.toml", text, &never), Err(vec![expected]), "key {key}");
    }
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
