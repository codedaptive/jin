// codechi:test zut
use std::cell::RefCell;
use std::path::{Path, PathBuf};

thread_local! {
    static CALLS: RefCell<Vec<(PathBuf, String, usize)>> = const { RefCell::new(Vec::new()) };
}

fn record_sweep(parent: &Path, prefix: &str, fields: usize) {
    CALLS.with(|calls| calls.borrow_mut().push((parent.to_path_buf(), prefix.to_owned(), fields)));
}

#[test]
fn sweep_marks_passes_parent_prefix_and_field_count_once() {
    CALLS.with(|calls| calls.borrow_mut().clear());
    let parent = Path::new("supplied-parent/nested");

    crate::watch::sweep_marks(parent, record_sweep);

    CALLS.with(|calls| {
        assert_eq!(calls.borrow().as_slice(), &[(parent.to_path_buf(), "jin-mark-".to_owned(), 4)]);
    });
}
