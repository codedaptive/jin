use std::path::Path;

use super::receipt_id;

#[test]
fn the_id_is_the_file_stem() {
    assert_eq!(receipt_id(Path::new("/r/validation/tensile/demo/3fa9c2e1b07d55a0.json")), "3fa9c2e1b07d55a0");
}

#[test]
fn a_path_with_no_name_gives_empty() {
    assert_eq!(receipt_id(Path::new("/")), "");
}
