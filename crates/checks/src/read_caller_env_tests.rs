use crate::read_check::read_check_tests::{minimal, never, read, strings, MINIMAL};
use crate::value_error::ValueError;
use crate::Check;

fn refused(at: usize, what: &str, fix: &str) -> Result<Check, Vec<ValueError>> {
    Err(vec![ValueError { at, what: what.to_string(), fix: fix.to_string() }])
}

#[test]
fn caller_env_keeps_its_names_in_order_and_refuses_each_bad_one_at_its_entry() {
    // MINIMAL is 38 bytes. `env = { MODEL_DIR = "x" }\n` is 26, so a caller_env line after it starts at 64.
    // `caller_env = ` is 13 bytes and `caller_env = [` 14: a value is at 51 after MINIMAL, a first item at 52.
    let env = "env = { MODEL_DIR = \"x\" }\n";
    let clash_fix = "env already sets it; remove it from caller_env";
    let rows = [
        (
            "the same name in env",
            // 64 + 14: the item is at 78.
            format!("{MINIMAL}{env}caller_env = [\"MODEL_DIR\"]\n"),
            refused(78, "`MODEL_DIR` in `caller_env` is `MODEL_DIR` in `env`", clash_fix),
        ),
        (
            "the name in env in another ASCII case",
            format!("{MINIMAL}{env}caller_env = [\"model_dir\"]\n"),
            refused(78, "`model_dir` in `caller_env` is `MODEL_DIR` in `env`", clash_fix),
        ),
        (
            "an empty name",
            format!("{MINIMAL}caller_env = [\"\"]\n"),
            refused(52, "an empty name in `caller_env`", "write a variable name, or remove the empty entry"),
        ),
        (
            "a name holding =",
            format!("{MINIMAL}caller_env = [\"A=1\"]\n"),
            refused(52, "`A=1` in `caller_env` holds `=`", "write the variable name only, without `=` or a value"),
        ),
        (
            "the run token",
            format!("{MINIMAL}caller_env = [\"CCJIN_RUN_TOKEN\"]\n"),
            refused(52, "`CCJIN_RUN_TOKEN` in `caller_env` is set by Jin for each run", "remove it from caller_env"),
        ),
        (
            "the run token in another ASCII case",
            format!("{MINIMAL}caller_env = [\"Ccjin_Run_Token\"]\n"),
            refused(52, "`Ccjin_Run_Token` in `caller_env` is set by Jin for each run", "remove it from caller_env"),
        ),
        (
            "a longer name that starts with the run token",
            format!("{MINIMAL}caller_env = [\"CCJIN_RUN_TOKENS\"]\n"),
            Ok(Check { caller_env: strings(&["CCJIN_RUN_TOKENS"]), ..minimal() }),
        ),
        (
            "a string, not a list",
            format!("{MINIMAL}caller_env = \"MODEL_DIR\"\n"),
            refused(51, "`caller_env` is not a list of strings", "write caller_env = [\"...\"]"),
        ),
        (
            "an item that is not a string",
            format!("{MINIMAL}caller_env = [1]\n"),
            refused(52, "an item of `caller_env` is not a string", "write it in quotes"),
        ),
        (
            "one bad entry among good ones",
            // 52 + `"A", ` (5): the empty entry is at 57.
            format!("{MINIMAL}caller_env = [\"A\", \"\", \"B\"]\n"),
            refused(57, "an empty name in `caller_env`", "write a variable name, or remove the empty entry"),
        ),
        (
            "good names, kept as written, not sorted",
            format!("{MINIMAL}caller_env = [\"Z\", \"A\"]\n"),
            Ok(Check { caller_env: strings(&["Z", "A"]), ..minimal() }),
        ),
    ];
    for (case, text, expected) in rows {
        assert_eq!(read("jin.toml", &text, &never), expected, "{case}");
    }
}
