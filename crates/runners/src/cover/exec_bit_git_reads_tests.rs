use super::exec_bit_git_reads::exec_bit_git_reads;

/// A row: its name, core.fileMode, the disk's exec bit and the bit wanted.
type Row = (&'static str, bool, Option<bool>, Option<bool>);

#[test]
fn exec_bit_git_reads_takes_the_disk_only_where_file_mode_is_on() {
    let rows: [Row; 6] = [
        ("file mode on, disk exec", true, Some(true), Some(true)),
        ("file mode on, disk not exec", true, Some(false), Some(false)),
        ("file mode on, no disk bit", true, None, None),
        ("file mode off, disk exec", false, Some(true), None),
        ("file mode off, disk not exec", false, Some(false), None),
        ("file mode off, no disk bit", false, None, None),
    ];
    let failures: Vec<String> = rows
        .into_iter()
        .filter_map(|(name, file_mode, disk, want)| {
            let got = exec_bit_git_reads(file_mode, disk);
            (got != want).then(|| format!("{name}: got {got:?}, want {want:?}"))
        })
        .collect();
    assert!(failures.is_empty(), "{failures:#?}");
}
