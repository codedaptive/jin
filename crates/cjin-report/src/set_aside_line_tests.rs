// codechi:test zut
use std::path::Path;

#[test]
fn set_aside_line_names_both_stores() {
    assert_eq!(
        crate::set_aside_line(Path::new("/r/.cjin/store.db"), Path::new("/r/.cjin/store-2.db")),
        "store set aside: /r/.cjin/store.db is no longer read; results are kept in /r/.cjin/store-2.db"
    );
}
