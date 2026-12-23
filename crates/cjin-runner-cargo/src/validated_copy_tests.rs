use super::copy_path;
use std::path::Path;

#[test]
fn identical_binaries_stage_inside_their_own_run_folder() {
    let binary = Path::new("cargo-work/build/debug/deps/sample-abc");
    for (folder, expected) in [
        ("state/staged/first", "state/staged/first/sample-abc-0123456789abcdef"),
        ("state/staged/second", "state/staged/second/sample-abc-0123456789abcdef"),
    ] {
        assert_eq!(copy_path(Path::new(folder), binary, "0123456789abcdef0011"), Path::new(expected));
    }
}
