use super::key;
use serde_json::json;
use std::path::Path;

#[test]
fn key_normalizes_checkout_target_and_freshness() {
    let rows = [
        (r"C:\repo", r"C:\repo\target", r"\\?\C:\repo\src\lib.rs", r"\??\C:\repo\target\debug\lib.rlib", "sample", true,
         r#"cargo-v3:linked-unit:{"filenames":["$TARGET\\debug\\lib.rlib"],"manifest_path":"$TOP\\src\\lib.rs","package_id":"sample"}"#),
        ("/x/top", "/x/top/target", r"\??\UNC\host\share\lib.rs", r"\\?\Volume{abc}\lib.rlib", "sample", false,
         r#"cargo-v3:linked-unit:{"filenames":["\\\\?\\Volume{abc}\\lib.rlib"],"manifest_path":"\\\\host\\share\\lib.rs","package_id":"sample"}"#),
        ("/x/top", "/x/top/target", "/x/top/src/lib.rs", "/x/top/target/debug/lib.rlib", "path+file:///x/top#sample@0.1.0", false,
         "cargo-v3:linked-unit:{\"filenames\":[\"$TARGET/debug/lib.rlib\"],\"manifest_path\":\"$TOP/src/lib.rs\",\"package_id\":\"path+file://$TOP#sample@0.1.0\"}"),
        ("/y/other", "/tmp/build", "/y/other/src/lib.rs", "/tmp/build/debug/lib.rlib", "path+file:///y/other#sample@0.1.0", true,
         "cargo-v3:linked-unit:{\"filenames\":[\"$TARGET/debug/lib.rlib\"],\"manifest_path\":\"$TOP/src/lib.rs\",\"package_id\":\"path+file://$TOP#sample@0.1.0\"}"),
        ("/x/top", "/x/top/target", "/x/top/src/other.rs", "/x/top/target/debug/lib.rlib", "path+file:///x/top#sample@0.1.0", false,
         "cargo-v3:linked-unit:{\"filenames\":[\"$TARGET/debug/lib.rlib\"],\"manifest_path\":\"$TOP/src/other.rs\",\"package_id\":\"path+file://$TOP#sample@0.1.0\"}"),
        ("/x/top", "/x/top/target", "/x/top2/src/lib.rs", "/x/top/target/debug/lib.rlib", "path+file:///x/top2#sample@0.1.0", false,
         "cargo-v3:linked-unit:{\"filenames\":[\"$TARGET/debug/lib.rlib\"],\"manifest_path\":\"/x/top2/src/lib.rs\",\"package_id\":\"path+file:///x/top2#sample@0.1.0\"}"),
    ];
    for (top, target, source, image, package, fresh, expected) in rows {
        let message = json!({"manifest_path": source, "filenames": [image], "package_id": package, "fresh": fresh});
        assert_eq!(key(&message, Path::new(top), Path::new(target)).unwrap(), expected, "{source} {fresh}");
    }
}

#[cfg(target_os = "macos")]
#[test]
fn key_replaces_the_canonical_top_under_a_linked_parent() {
    let top = tempfile::tempdir_in("/tmp").unwrap();
    let canonical = crate::cargo_path(top.path(), plain_path::canonical).unwrap();
    let message = json!({"manifest_path": canonical.join("src/lib.rs")});
    let expected = r#"cargo-v3:linked-unit:{"manifest_path":"$TOP/src/lib.rs"}"#;
    assert_eq!(key(&message, top.path(), &top.path().join("target")).unwrap(), expected);
}
