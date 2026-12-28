// codechi:test zut
use crate::{Ending, RunError};

#[test]
fn file_not_found_names_the_file_and_test() {
    assert_eq!(RunError::file_not_found("p:t", "t.py"), RunError::from(Ending::FileNotFound {
        file: "t.py".into(),
        message: "t.py not found: the run of p:t could not find its own file, so nothing is stored for it".into(),
    }));
}
