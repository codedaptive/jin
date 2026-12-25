// codechi:test zut
use crate::ting_wait_line::ting_wait_line;

#[test]
fn ting_wait_line_names_the_folder() {
    assert_eq!(
        ting_wait_line(std::path::Path::new("/tmp/repo")),
        "the --within bound passed while Jin waited for Ting to be ready for /tmp/repo; the wait was stopped."
    );
}
