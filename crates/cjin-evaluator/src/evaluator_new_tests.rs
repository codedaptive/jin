use crate::Evaluator;
use cjin_rows::RowSource;
use std::path::Path;

#[test]
fn new_stores_top_in_plain_form() {
    assert_eq!(Evaluator::new(Path::new(r"\\?\C:\x")).top(), Path::new(r"C:\x"));
}
