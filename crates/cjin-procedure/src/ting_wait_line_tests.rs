// codechi:test zut
use crate::ting_wait_line::ting_wait_line;

#[test]
fn ting_wait_line_names_the_folder() {
    for (state, expected) in [
        (Some("pendingChanges.modified 2, index.state indexing"), "the --within bound passed while Jin waited for Ting to be ready for /tmp/repo; the wait was stopped; Ting last said pendingChanges.modified 2, index.state indexing."),
        (None, "the --within bound passed while Jin waited for Ting to be ready for /tmp/repo; the wait was stopped; Ting last said no state."),
    ] {
        assert_eq!(ting_wait_line(std::path::Path::new("/tmp/repo"), state), expected, "{state:?}");
    }
}
