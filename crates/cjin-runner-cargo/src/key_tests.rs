use super::key;
use serde_json::json;
use std::path::Path;

#[test]
fn the_published_archive_is_not_a_different_compilation() {
    let archive = "/target/debug/deps/libsample-0123456789abcdef.rlib";
    let metadata = "/target/debug/deps/libsample-0123456789abcdef.rmeta";
    let published = "/target/debug/libsample.rlib";
    let expected = r#"cargo-v3:linked-unit:{"filenames":["$TARGET/debug/deps/libsample-0123456789abcdef.rlib","$TARGET/debug/deps/libsample-0123456789abcdef.rmeta"]}"#;
    for files in [vec![archive, published, metadata], vec![archive, metadata]] {
        assert_eq!(key(&json!({"filenames": files}), Path::new("/repo"), Path::new("/target")), expected);
    }
}

#[test]
fn key_normalizes_checkout_target_and_freshness() {
    let rows = [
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
        assert_eq!(key(&message, Path::new(top), Path::new(target)), expected, "{source} {fresh}");
    }
}
