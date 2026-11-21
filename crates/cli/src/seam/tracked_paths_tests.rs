use super::tracked_paths::tracked_paths;
use std::path::PathBuf;

fn strings(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_string()).collect()
}

fn paths(list: &[&str]) -> Vec<PathBuf> {
    list.iter().map(PathBuf::from).collect()
}

#[test]
fn tracked_paths_keeps_the_utf8_paths_in_order() {
    // input paths, then the UTF-8 paths the answer must carry.
    let rows: [(&[&str], &[&str]); 3] = [
        (&["b.rs", "a/tensile.toml", "tensile.toml"], &["b.rs", "a/tensile.toml", "tensile.toml"]),
        (&[], &[]),
        (&["a b", "c\nd"], &["a b", "c\nd"]),
    ];
    for (input, want) in rows {
        assert_eq!(tracked_paths(paths(input)), (strings(want), Vec::new()), "input {input:?}");
    }
}

#[cfg(unix)]
#[test]
fn tracked_paths_keeps_a_path_that_is_not_utf8_apart_as_lossy_text() {
    use std::ffi::OsStr;
    use std::os::unix::ffi::OsStrExt;
    let raw = |bytes: &[u8]| PathBuf::from(OsStr::from_bytes(bytes));
    let input = vec![raw(b"ok/tensile.toml"), raw(b"bad\xff/tensile.toml"), raw(b"c"), raw(b"x\xfe")];
    assert_eq!(
        tracked_paths(input),
        (strings(&["ok/tensile.toml", "c"]), strings(&["bad\u{fffd}/tensile.toml", "x\u{fffd}"]))
    );
}
