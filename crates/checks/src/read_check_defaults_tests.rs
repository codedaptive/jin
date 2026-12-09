use crate::read_check::read_check_tests::{always, minimal, never, read, strings, MINIMAL};
use crate::{Check, Cover};

#[test]
fn a_command_check_or_a_named_runner_needs_no_worked_out_runner() {
    let command = "[[check]]\nid = \"a\"\nrun = \"scripts/x.sh\"\nkind = \"command\"\n";
    assert_eq!(read("jin.toml", command, &never).map(|c| c.runner), Ok(None));
    let named = "[[check]]\nid = \"a\"\nrun = \"scripts/x.sh\"\nrunner = \"tap\"\n";
    assert_eq!(read("jin.toml", named, &never).map(|c| c.runner), Ok(Some("tap".to_string())));
}

#[test]
fn the_started_script_is_kept_whatever_the_check_covers() {
    let text = "[[check]]\nid = \"a\"\nrun = \"tools/check.sh\"\nkind = \"command\"\ncovers = [\"src\"]\n";
    let check = read("jin.toml", text, &always).unwrap();
    assert_eq!(check.cover, Cover::Paths(strings(&["src"])));
    assert_eq!(check.starts, Some("tools/check.sh".to_string()));
}

#[test]
fn a_measure_is_fresh_unless_the_file_says_and_a_test_is_not() {
    let measure = "[[check]]\nid = \"a\"\nrun = \"bench.sh\"\nkind = \"measure\"\nnumbers = { qps = {} }\n";
    assert_eq!(read("jin.toml", measure, &never).map(|c| c.fresh), Ok(Some(true)));
    assert_eq!(read("jin.toml", MINIMAL, &never).map(|c| c.fresh), Ok(None));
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
