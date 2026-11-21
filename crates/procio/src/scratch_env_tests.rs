use std::ffi::OsString;
use std::path::Path;

use crate::scratch_env::scratch_env;

#[test]
fn scratch_env_points_home_xdg_and_tmpdir_into_the_home() {
    let expected: Vec<(OsString, OsString)> = [
        ("HOME", "/s/h"),
        ("XDG_CONFIG_HOME", "/s/h/.config"),
        ("XDG_DATA_HOME", "/s/h/.local/share"),
        ("XDG_CACHE_HOME", "/s/h/.cache"),
        ("XDG_STATE_HOME", "/s/h/.local/state"),
        ("TMPDIR", "/s/h/tmp"),
    ]
    .into_iter()
    .map(|(name, value)| (name.into(), value.into()))
    .collect();
    assert_eq!(scratch_env(Path::new("/s/h")), expected);
}
