use std::fs;
use std::io::{self, Cursor};

use tempfile::TempDir;

use super::write_atomic_with;

/// Case, the bytes streamed, whether the closure fails after streaming, the target's bytes after.
type Row = (&'static str, &'static [u8], bool, Option<&'static [u8]>);

#[test]
fn what_the_closure_streams_lands_at_the_target_and_an_error_leaves_nothing() {
    let rows: [Row; 2] = [
        ("a reader copied in", b"line one\n\xff\xfe caf\xc3\xa9\n", false, Some(b"line one\n\xff\xfe caf\xc3\xa9\n")),
        ("a closure that fails", b"half written", true, None),
    ];
    for (case, bytes, fails, expected) in rows {
        let root = TempDir::new().unwrap();
        let scratch = root.path().join("tmp");
        let target = root.path().join("a/b/c.log");
        let result = write_atomic_with(&target, &scratch, |file| {
            io::copy(&mut Cursor::new(bytes), file)?;
            if fails {
                return Err(io::Error::other("the source broke"));
            }
            Ok(())
        });
        assert_eq!(result.is_err(), fails, "{case}");
        assert_eq!(fs::read(&target).ok().as_deref(), expected, "{case}");
        assert_eq!(fs::read_dir(&scratch).unwrap().count(), 0, "{case}");
    }
}
