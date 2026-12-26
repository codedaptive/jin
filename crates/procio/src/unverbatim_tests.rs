use crate::unverbatim::unverbatim;

#[test]
fn unverbatim_gives_the_plain_form() {
    let cases = [
        ("win32 drive", r"\\?\C:\a\b", r"C:\a\b"),
        ("nt drive", r"\??\C:\a", r"C:\a"),
        ("win32 unc", r"\\?\UNC\srv\share\f", r"\\srv\share\f"),
        ("nt unc", r"\??\UNC\srv\share", r"\\srv\share"),
        ("plain drive", r"C:\a", r"C:\a"),
        ("posix", "/tmp/x", "/tmp/x"),
        ("plain unc", r"\\srv\share\f", r"\\srv\share\f"),
        ("pipe", r"\\.\pipe\x", r"\\.\pipe\x"),
        ("win32 drive root", r"\\?\C:\", r"C:\"),
        ("relative named unc", r"UNC\x", r"UNC\x"),
    ];
    for (label, input, expected) in cases {
        assert_eq!(unverbatim(input), expected, "{label}");
    }
}
