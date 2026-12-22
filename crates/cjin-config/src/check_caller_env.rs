use std::path::Path;

const TEST_ENV: &[&str] = &[
    "TMPDIR", "HOME", "XDG_CONFIG_HOME", "XDG_DATA_HOME", "XDG_CACHE_HOME", "XDG_STATE_HOME",
    "USERPROFILE", "APPDATA", "LOCALAPPDATA", "TEMP", "TMP", "HOMEDRIVE", "HOMEPATH",
    "LANG", "LC_ALL", "TZ", "PYTHONDONTWRITEBYTECODE", "PYTHONPYCACHEPREFIX",
];

pub(super) fn check_caller_env(names: &[String], path: &Path) -> Result<(), String> {
    for name in names {
        if name.contains('=') {
            return Err(format!("{}: caller_env: {name} contains '='; list only the variable name", path.display()));
        }
        let upper = name.to_ascii_uppercase();
        if upper.starts_with("JIN_") || TEST_ENV.contains(&upper.as_str()) {
            return Err(format!(
                "{}: caller_env: {name} is set by Jin for every test run, so the test never sees the caller's value; remove it from caller_env",
                path.display()
            ));
        }
    }
    Ok(())
}
