use ccvcslib::{FileKindSettings, RevisionEntryKind};

use super::entry_file_kind::entry_file_kind;

/// A row: its name, the index kind, core.fileMode, core.symlinks, the disk's exec bit, and the kind and offered bit
/// wanted.
type Row = (
    &'static str,
    Option<RevisionEntryKind>,
    bool,
    bool,
    Option<bool>,
    (Option<RevisionEntryKind>, Option<bool>),
);

const LINK: Option<RevisionEntryKind> = Some(RevisionEntryKind::Link);
const FILE: Option<RevisionEntryKind> = Some(RevisionEntryKind::File);
const EXEC: Option<RevisionEntryKind> = Some(RevisionEntryKind::ExecutableFile);

#[test]
fn entry_file_kind_keeps_a_link_only_where_symlinks_is_off_and_offers_the_disk_bit_by_file_mode() {
    let rows: [Row; 14] = [
        ("index link, symlinks off, file mode on, disk exec", LINK, true, false, Some(true), (LINK, None)),
        ("index link, symlinks off, file mode off, disk exec", LINK, false, false, Some(true), (LINK, None)),
        ("index link, symlinks on, file mode on, disk exec", LINK, true, true, Some(true), (FILE, Some(true))),
        ("index link, symlinks on, file mode on, disk not exec", LINK, true, true, Some(false), (FILE, Some(false))),
        ("index link, symlinks on, file mode off, disk exec", LINK, false, true, Some(true), (FILE, None)),
        ("index link, symlinks on, no disk bit", LINK, true, true, None, (FILE, None)),
        ("index exec, file mode on, disk not exec", EXEC, true, true, Some(false), (EXEC, Some(false))),
        ("index exec, file mode off, disk not exec", EXEC, false, false, Some(false), (EXEC, None)),
        ("index exec, file mode on, no disk bit", EXEC, true, false, None, (EXEC, None)),
        ("index file, file mode on, disk exec", FILE, true, false, Some(true), (FILE, Some(true))),
        ("index file, file mode off, disk exec", FILE, false, true, Some(true), (FILE, None)),
        ("untracked, file mode on, disk exec", None, true, false, Some(true), (None, Some(true))),
        ("untracked, file mode on, disk not exec", None, true, true, Some(false), (None, Some(false))),
        ("untracked, file mode off, disk exec", None, false, false, Some(true), (None, None)),
    ];
    let failures: Vec<String> = rows
        .into_iter()
        .filter_map(|(name, kind, file_mode, symlinks, disk, want)| {
            let got = entry_file_kind(kind, FileKindSettings { file_mode, symlinks }, disk);
            (got != want).then(|| format!("{name}: got {got:?}, want {want:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
