use super::recopied_by_cargo::recopied_by_cargo;
use cjin_tracer::Process;
use std::path::Path;

#[test]
fn only_cargo_can_recopy_identical_bytes() {
    let path = Path::new("build-script-build");
    for (after, launched_cargo, second_path, expected) in [
        ("abc", true, Path::new("other"), true),
        ("def", true, Path::new("other"), false),
        ("abc", true, path, false),
        ("abc", false, Path::new("other"), false),
    ] {
        let processes = [("bin/cargo", path), ("bin/rustdoc", second_path)].map(|(image, file)| Process {
            image: image.into(),
            paths: [(file.to_owned(), "read")].into(),
            ..Process::default()
        });
        assert_eq!(
            recopied_by_cargo("abc", after, launched_cargo, path, processes.iter()),
            expected,
            "{after} {launched_cargo} {second_path:?}"
        );
    }
}
