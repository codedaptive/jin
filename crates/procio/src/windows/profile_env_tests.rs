use std::ffi::OsString;
use std::path::Path;

use crate::windows::profile_env::profile_env;

#[test]
fn profile_env_points_the_windows_homes_into_the_home() {
    for (name, home, expected) in [
        (
            "home on a drive gets all seven",
            r"C:\Users\bob\AppData\Local\Temp\tensile-home-1",
            vec![
                ("USERPROFILE", r"C:\Users\bob\AppData\Local\Temp\tensile-home-1"),
                ("APPDATA", r"C:\Users\bob\AppData\Local\Temp\tensile-home-1\AppData\Roaming"),
                ("LOCALAPPDATA", r"C:\Users\bob\AppData\Local\Temp\tensile-home-1\AppData\Local"),
                ("TEMP", r"C:\Users\bob\AppData\Local\Temp\tensile-home-1\tmp"),
                ("TMP", r"C:\Users\bob\AppData\Local\Temp\tensile-home-1\tmp"),
                ("HOMEDRIVE", "C:"),
                ("HOMEPATH", r"\Users\bob\AppData\Local\Temp\tensile-home-1"),
            ],
        ),
        (
            "home with no drive letter gets no HOMEDRIVE or HOMEPATH",
            r"\\server\share\h",
            vec![
                ("USERPROFILE", r"\\server\share\h"),
                ("APPDATA", r"\\server\share\h\AppData\Roaming"),
                ("LOCALAPPDATA", r"\\server\share\h\AppData\Local"),
                ("TEMP", r"\\server\share\h\tmp"),
                ("TMP", r"\\server\share\h\tmp"),
            ],
        ),
    ] {
        let expected: Vec<(OsString, OsString)> =
            expected.into_iter().map(|(name, value)| (name.into(), value.into())).collect();
        assert_eq!(profile_env(Path::new(home)), expected, "{name}");
    }
}
