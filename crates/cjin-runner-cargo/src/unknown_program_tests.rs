// codechi:test zut
use super::unknown_program;
use std::path::{Path, PathBuf};

#[test]
fn only_untracked_local_programs_need_wide_cover() {
    let tracked = ["bin/tool".to_owned()].into();
    for (case, image, expected) in [
        ("unknown", "/repo/target/debug/tool", true),
        ("producer", "/repo/built", false),
        ("private", "/repo/state/tool", false),
        ("external", "/other/tool", false),
        ("tracked", r"/repo/bin\tool", false),
        ("dep-info", "/repo/listed.exe", false),
    ] {
        let image = PathBuf::from(image);
        let unknown = unknown_program(
            [&image], Path::new("/repo"), &tracked, Path::to_path_buf,
            |path| path.starts_with("/repo/state"),
            |file, _| file == Path::new("/repo/built"),
            |path| path == Path::new("/repo/listed.d"),
        );
        assert_eq!(unknown.contains(image.as_path()), expected, "{case}");
    }
}
