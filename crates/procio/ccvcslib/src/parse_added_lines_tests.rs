use crate::parse_added_lines::parse_added_lines;
use crate::{AddedLines, LineRange, VcsError};

type Row<'a> = (&'a [u8], Result<Vec<AddedLines>, VcsError>);

fn files(entries: &[(&str, &[(u32, u32)])]) -> Result<Vec<AddedLines>, VcsError> {
    Ok(entries
        .iter()
        .map(|(path, runs)| AddedLines {
            path: path.into(),
            lines: runs.iter().map(|&(start, end)| LineRange { start, end }).collect(),
        })
        .collect())
}

#[test]
fn parse_added_lines_reads_each_diff() {
    let unreadable = || Err(VcsError::Failed("diff output not readable".into()));
    let rows: [Row; 20] = [
        (b"diff --git a.rs a.rs\nindex 1111111..2222222 100644\n--- a.rs\n+++ a.rs\n@@ -3 +3 @@\n-old\n+new\n", files(&[("a.rs", &[(3, 4)])])),
        (b"diff --git a.rs a.rs\n--- a.rs\n+++ a.rs\n@@ -10,0 +11,3 @@ fn main() {\n+x\n+y\n+z\n", files(&[("a.rs", &[(11, 14)])])),
        (b"diff --git a.rs a.rs\n--- a.rs\n+++ a.rs\n@@ -4,2 +3,0 @@\n-gone\n-also gone\n", files(&[("a.rs", &[])])),
        (
            b"diff --git a.rs a.rs\n--- a.rs\n+++ a.rs\n@@ -1 +1,2 @@\n-a\n+b\n+c\n@@ -9,0 +11 @@\n+d\n\
diff --git src/b.py src/b.py\n--- src/b.py\n+++ src/b.py\n@@ -5,2 +5,2 @@\n-e\n-f\n+g\n+h\n",
            files(&[("a.rs", &[(1, 3), (11, 12)]), ("src/b.py", &[(5, 7)])]),
        ),
        (
            b"diff --git f.txt f.txt\nindex 1..2 100644\n--- f.txt\n+++ f.txt\n@@ -2 +2 @@\n-two\n+TWO\n@@ -5 +5,2 @@\n-five\n+four-a\n+four-b\n\
diff --git g.txt g.txt\nindex 3..4 100644\n--- g.txt\n+++ g.txt\n@@ -2 +1,0 @@\n-b\n",
            files(&[("f.txt", &[(2, 3), (5, 7)]), ("g.txt", &[])]),
        ),
        (b"--- b.rs\n+++ b.rs\n@@ -0,0 +1 @@\n+b\n--- a.rs\n+++ a.rs\n@@ -0,0 +2 @@\n+a\n", files(&[("a.rs", &[(2, 3)]), ("b.rs", &[(1, 2)])])),
        (
            b"diff --git gone.rs gone.rs\ndeleted file mode 100644\nindex 1111111..0000000\n--- gone.rs\n+++ /dev/null\n\
@@ -1,2 +0,0 @@\n-a\n-b\ndiff --git kept.rs kept.rs\n--- kept.rs\n+++ kept.rs\n@@ -0,0 +1 @@\n+k\n",
            files(&[("kept.rs", &[(1, 2)])]),
        ),
        (
            b"diff --git new.rs new.rs\nnew file mode 100644\nindex 0000000..3333333\n--- /dev/null\n+++ new.rs\n\
@@ -0,0 +1,3 @@\n+one\n+two\n+three\n",
            files(&[("new.rs", &[(1, 4)])]),
        ),
        (b"diff --git my file.rs my file.rs\n--- my file.rs\t\n+++ my file.rs\t\n@@ -0,0 +2 @@\n+x\n", files(&[("my file.rs", &[(2, 3)])])),
        (b"--- \"caf\\303\\251.rs\"\n+++ \"caf\\303\\251.rs\"\n@@ -0,0 +1 @@\n+x\n", files(&[("caf\u{e9}.rs", &[(1, 2)])])),
        (b"--- \"a\\\"b\\\\c.rs\"\n+++ \"a\\\"b\\\\c.rs\"\n@@ -0,0 +4 @@\n+x\n", files(&[("a\"b\\c.rs", &[(4, 5)])])),
        (b"--- notes.md\n+++ notes.md\n@@ -0,0 +1,2 @@\n+++ not a file\n+@@ -1 +1 @@\n", files(&[("notes.md", &[(1, 3)])])),
        (b"--- a.rs\n+++ a.rs\n@@ -0,0 +1 @@\n+++ /dev/null\n@@ -5,0 +6 @@\n+x\n", files(&[("a.rs", &[(1, 2), (6, 7)])])),
        (
            b"--- a.rs\n+++ a.rs\n@@ -3 +3 @@\n-old\n\\ No newline at end of file\n+new\n\\ No newline at end of file\n\
--- b.rs\n+++ b.rs\n@@ -0,0 +1 @@\n+b\n",
            files(&[("a.rs", &[(3, 4)]), ("b.rs", &[(1, 2)])]),
        ),
        (
            b"diff --git img.png img.png\nindex 1111111..2222222 100644\nBinary files img.png and img.png differ\n\
diff --git run.sh run.sh\nold mode 100644\nnew mode 100755\n",
            files(&[]),
        ),
        (b"", files(&[])),
        (b"--- a.rs\n+++ a.rs\n@@ -1 +x @@\n+x\n", unreadable()),
        (b"+++ \"a\\q.rs\"\n@@ -0,0 +1 @@\n+x\n", unreadable()),
        (b"--- a.rs\n+++ a.rs\n@@ -0,0 +1,3 @@\n+one\n+two\n", unreadable()),
        (b"--- a.rs\n+++ a.rs\n@@ -0,0 +1,2 @@\n+one", unreadable()),
    ];
    for (diff, expected) in rows {
        assert_eq!(parse_added_lines(diff), expected, "{}", String::from_utf8_lossy(diff));
    }
}
