use std::path::Path;

use crate::trace::windows::device_name::is_device;

#[test]
fn is_device_names_the_console_devices() {
    let mut failures = Vec::new();
    for (input, expected) in [
        ("CONIN$", true),
        ("conin$", true),
        ("CONOUT$", true),
        ("conout$", true),
        (r"C:\work\CONIN$", true),
        ("CONIN$.txt", true),
        ("CONOUT$.log", true),
        (r"\\.\CONIN$", true),
        ("CONIN$ ", true),
        ("CON", true),
        ("nul", true),
        ("CONIN", false),
        ("CONOUT", false),
        ("CONOUT$X", false),
        ("CONIN$$", false),
        ("CONINX", false),
        ("main.rs", false),
    ] {
        let actual = is_device(Path::new(input));
        if actual != expected {
            failures.push(format!("{input:?}: expected {expected}, got {actual}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
