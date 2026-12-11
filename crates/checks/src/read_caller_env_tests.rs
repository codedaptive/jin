use crate::read_check::read_check_tests::{minimal, never, read, strings, MINIMAL};
use crate::value_error::ValueError;
use crate::Check;

fn refused(at: usize, what: &str, fix: &str) -> Result<Check, Vec<ValueError>> {
    Err(vec![ValueError { at, what: what.to_string(), fix: fix.to_string() }])
}

fn home_refused(at: usize, name: &str) -> Result<Check, Vec<ValueError>> {
    refused(
        at,
        &format!("`{name}` in `caller_env` is set by reproduce for its scratch home"),
        "name the variable that holds the folder the tests read, such as the model's own",
    )
}

#[test]
fn caller_env_keeps_its_names_in_order_and_refuses_each_bad_one_at_its_entry() {
    let env = "env = { MODEL_DIR = \"x\" }\n";
    let clash_fix = "env already sets it; remove it from caller_env";
    let rows = [
        (
            "the same name in env",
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

#[test]
fn caller_env_refuses_each_scratch_home_name_in_any_ascii_case() {
    let written = [
        "HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_CACHE_HOME", "XDG_STATE_HOME", "TMPDIR", "USERPROFILE",
        "APPDATA", "LOCALAPPDATA", "TEMP", "TMP", "HOMEDRIVE", "HOMEPATH", "Home", "Xdg_Config_Home",
        "Xdg_Data_Home", "Xdg_Cache_Home", "Xdg_State_Home", "TmpDir", "UserProfile", "AppData", "LocalAppData",
        "Temp", "Tmp", "HomeDrive", "HomePath",
    ];
    let mut rows: Vec<(String, String, Result<Check, Vec<ValueError>>)> = written
        .iter()
        .map(|name| {
            (format!("{name} refused"), format!("{MINIMAL}caller_env = [\"{name}\"]\n"), home_refused(52, name))
        })
        .collect();
    for near in ["HOMES", "XDG_CONFIG_HOMES"] {
        rows.push((
            format!("{near} accepted"),
            format!("{MINIMAL}caller_env = [\"{near}\"]\n"),
            Ok(Check { caller_env: strings(&[near]), ..minimal() }),
        ));
    }
    rows.push((
        "a home name also in env".to_string(),
        format!("{MINIMAL}env = {{ HOME = \"x\" }}\ncaller_env = [\"HOME\"]\n"),
        home_refused(73, "HOME"),
    ));
    for (case, text, expected) in rows {
        assert_eq!(read("jin.toml", &text, &never), expected, "{case}");
    }
}
