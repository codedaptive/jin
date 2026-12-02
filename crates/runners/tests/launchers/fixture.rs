use super::support::{check, TempDir};
use checks::{Check, Kind};
use std::fs;

pub fn fixture(dir: &TempDir, runner: &str, words: &[&str]) -> Check {
    let mut check = check(Kind::Test, Some(runner), words);
    for (name, folder) in [
        ("HOME", "home"), ("TMPDIR", "tmp"), ("XDG_CONFIG_HOME", "config"),
        ("XDG_CACHE_HOME", "cache"), ("XDG_DATA_HOME", "data"), ("XDG_STATE_HOME", "state"),
        ("npm_config_cache", "npm-cache"), ("NODE_COMPILE_CACHE", "node-cache"),
        ("YARN_CACHE_FOLDER", "yarn-cache"), ("BUN_INSTALL_CACHE_DIR", "bun-cache"),
        ("PIP_CACHE_DIR", "pip-cache"), ("UV_CACHE_DIR", "uv-cache"),
        ("PDM_CACHE_DIR", "pdm-cache"), ("HATCH_DATA_DIR", "hatch-data"),
        ("HATCH_CACHE_DIR", "hatch-cache"), ("WORKON_HOME", "virtualenvs"),
    ] {
        let path = dir.outside(folder);
        fs::create_dir(&path).unwrap();
        check.env.insert(name.into(), path.to_string_lossy().into_owned());
    }
    for (name, value) in [
        ("PIP_NO_INDEX", "1"), ("UV_OFFLINE", "1"), ("COREPACK_ENABLE_NETWORK", "0"),
        ("PYTHONDONTWRITEBYTECODE", "1"), ("POETRY_VIRTUALENVS_CREATE", "false"),
        ("PDM_USE_VENV", "false"), ("PDM_CHECK_UPDATE", "false"),
        ("PIPENV_NOSPIN", "1"), ("PIPENV_SKIP_LOCK", "1"),
    ] {
        check.env.insert(name.into(), value.into());
    }
    for (name, file) in [("COUNTER", "counter"), ("STABLE", "stable")] {
        check.env.insert(name.into(), dir.outside(file).to_string_lossy().into_owned());
    }
    check
}
