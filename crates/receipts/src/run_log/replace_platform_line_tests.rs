use super::replace_platform_line;

#[test]
fn a_run_replaces_its_platform_line_and_keeps_the_others() {
    let new = "T2 linux-x86_64 proven new";
    let rows: [(&str, &str); 6] = [
        ("", "T2 linux-x86_64 proven new\n"),
        ("T1 macos-aarch64 failed a\n", "T1 macos-aarch64 failed a\nT2 linux-x86_64 proven new\n"),
        (
            "T1 macos-aarch64 failed a\nT1 linux-x86_64 failed old\nT1 windows-x86_64 proven b\n",
            "T1 macos-aarch64 failed a\nT2 linux-x86_64 proven new\nT1 windows-x86_64 proven b\n",
        ),
        (
            "T1 linux-x86_64 failed ours\nT1 macos-aarch64 proven a\nT1 linux-x86_64 proven theirs\n",
            "T2 linux-x86_64 proven new\nT1 macos-aarch64 proven a\n",
        ),
        ("garbage\nT1 linux-x86_64 failed old\n", "garbage\nT2 linux-x86_64 proven new\n"),
        ("T1 macos-aarch64 failed a\n\nT1 linux-x86_64 failed old", "T1 macos-aarch64 failed a\nT2 linux-x86_64 proven new\n"),
    ];
    for (index, (text, expected)) in rows.into_iter().enumerate() {
        assert_eq!(replace_platform_line(text, new), expected, "row {index}");
    }
}
