use std::collections::BTreeSet;
use std::path::PathBuf;

use receipts::{CoverEntry, EntryContent};

use super::folder_read::FolderRead;

#[test]
fn entries_gives_every_entry_of_the_read_in_order() {
    let entry =
        |path: &str, bytes: &[u8]| CoverEntry { path: path.into(), content: EntryContent::file(false, bytes.to_vec()) };
    let read = FolderRead {
        entries: vec![entry("a.rs", b"a"), entry("src/b.rs", b"b")],
        tracked: BTreeSet::new(),
        root: PathBuf::from("/repo"),
        left_out: BTreeSet::new(),
    };
    assert_eq!(read.entries(), vec![entry("a.rs", b"a"), entry("src/b.rs", b"b")].as_slice());
}
