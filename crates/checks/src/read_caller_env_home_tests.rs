use crate::read_check::read_check_tests::{minimal, never, read, strings, MINIMAL};
use crate::value_error::ValueError;
use crate::Check;

fn refused(at: usize, name: &str) -> Result<Check, Vec<ValueError>> {
    Err(vec![ValueError {
        at,
        what: format!("`{name}` in `caller_env` is set by reproduce for its scratch home"),
        fix: "name the variable that holds the folder the tests read, such as the model's own".to_string(),
    }])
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
        .map(|name| (format!("{name} refused"), format!("{MINIMAL}caller_env = [\"{name}\"]\n"), refused(52, name)))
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
        refused(73, "HOME"),
    ));
    for (case, text, expected) in rows {
        assert_eq!(read("jin.toml", &text, &never), expected, "{case}");
    }
}
