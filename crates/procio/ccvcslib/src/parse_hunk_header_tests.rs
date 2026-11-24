use crate::parse_hunk_header::parse_hunk_header;

type Row<'a> = (&'a [u8], Option<(u32, u32, u32)>);

#[test]
fn parse_hunk_header_reads_each_line() {
    let rows: [Row; 15] = [
        (b"@@ -3,2 +5,4 @@", Some((2, 5, 4))),
        (b"@@ -7 +9 @@", Some((1, 9, 1))),
        (b"@@ -4,3 +3,0 @@", Some((3, 3, 0))),
        (b"@@ -0,0 +1,3 @@", Some((0, 1, 3))),
        (b"@@ -10,0 +11,2 @@ fn main() {", Some((0, 11, 2))),
        (b"@@ -1 +1", None),
        (b"@@ -1 +1 @", None),
        (b"@@ -1 +1 @@x", None),
        (b"@@ 1 +1 @@", None),
        (b"@@ -1 1 @@", None),
        (b"@@ -a +1 @@", None),
        (b"@@ -1 +1,x @@", None),
        (b"@@ -1 ++1 @@", None),
        (b"@@ -1, +1 @@", None),
        (b"@@ -1 +99999999999 @@", None),
    ];
    for (line, expected) in rows {
        assert_eq!(parse_hunk_header(line), expected, "{}", String::from_utf8_lossy(line));
    }
}
