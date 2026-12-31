// codechi:test zut
use super::is_noise;
use std::path::Path;

#[test]
fn is_noise_rows() {
    let temp = Path::new("/no-temp");
    let rows = [
        ("backslash pycache", "/w", r"C:\w\pkg\__pycache__\m.cpython-312.pyc", true),
        ("slash pycache", "/w", "/w/pkg/__pycache__/m.cpython-312.pyc", true),
        ("backslash cargo registry", "/w", r"C:\Users\u\.cargo\registry\index\x", true),
        ("backslash source file", "/w", r"C:\w\pkg\m.py", false),
        ("similar name", "/w", r"C:\w\pkg\__pycache__x\m.py", false),
        ("verbatim top pycache", r"\\?\C:\w", r"\\?\C:\w\pkg\__pycache__\m.cpython-312.pyc", true),
        ("verbatim top source file", r"\\?\C:\w", r"\\?\C:\w\pkg\m.py", false),
    ];
    for (case, top, path, expected) in rows {
        assert_eq!(is_noise(Path::new(path), temp, || Path::new(top)), expected, "{case}");
    }
}
