use std::path::Path;

use crate::trace::windows::is_native_device::is_native_device;

#[test]
fn is_native_device_matches_the_device_prefix() {
    let mut failures = Vec::new();
    for (input, expected) in [
        (r"\Device\", true),
        (r"\Device\NamedPipe\jin", true),
        (r"\Device\HarddiskVolume3\work\main.rs", true),
        (r"\device\Null", true),
        (r"\DEVICE\Null", true),
        (r"\dEvIcE\Null", true),
        ("", false),
        (r"\Device", false),
        (r"\Devices\Null", false),
        (r"\Devic\Null", false),
        (r"Device\Null", false),
        (r"\\Device\Null", false),
        ("/Device/Null", false),
        (r"\Device/Null", false),
        (r"\??\Device\Null", false),
        (r"C:\Device\Null", false),
    ] {
        let actual = is_native_device(Path::new(input));
        if actual != expected {
            failures.push(format!("{input:?}: expected {expected}, got {actual}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
