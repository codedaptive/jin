// codechi:test zut
use super::compilation::Compilation;
use serde_json::json;
use std::path::Path;

#[test]
fn owns_matches_the_dep_info_rustc_writes_for_its_unit() {
    let dir = Path::new("target/debug/build/one-0123456789abcdef");
    let unit = |target, image| Compilation {
        message: json!({"target":target, "profile":{"test":false}}),
        package: "one".into(), image, hash: String::new(), fresh: false,
    };
    let script = unit(json!({"kind":["custom-build"], "name":"build-script-build"}), dir.join("build-script-build"));
    let unnamed = unit(json!({"kind":["custom-build"]}), script.image.clone());
    let lib = unit(json!({"kind":["lib"], "name":"one"}), "target/debug/deps/libone-0123456789abcdef.rlib".into());
    let hashed = "build_script_build-0123456789abcdef.d";
    for (row, compilation, path, expected) in [
        ("hashed", &script, dir.join(hashed), true),
        ("unhashed", &script, dir.join("build_script_build.d"), true),
        ("another folder", &script, Path::new("target/debug/build/two").join(hashed), false),
        ("another target name", &script, dir.join("other_script-0123456789abcdef.d"), false),
        ("no target name", &unnamed, dir.join(hashed), false),
        ("published image", &script, dir.join("build-script-build.d"), true),
        ("library", &lib, "target/debug/deps/one-0123456789abcdef.d".into(), true),
        ("wrong extension", &script, dir.join("build_script_build.o"), false),
        ("short hash", &script, dir.join("build_script_build-abcd.d"), false),
        ("nonhex hash", &script, dir.join("build_script_build-0123456789abcdeg.d"), false),
    ] {
        assert_eq!(compilation.owns(&path), expected, "{row}");
    }
}
