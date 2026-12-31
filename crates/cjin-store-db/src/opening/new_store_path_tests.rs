// codechi:test zut
use super::new_store_path;
use std::path::Path;

#[test]
fn each_store_in_the_line_has_its_own_path() {
    for (number, expected) in [
        (1, "/state/proof.db"),
        (2, "/state/proof.2.db"),
        (3, "/state/proof.3.db"),
        (10, "/state/proof.10.db"),
    ] {
        assert_eq!(new_store_path(Path::new("/state"), "proof", number), Path::new(expected), "store {number}");
    }
}
