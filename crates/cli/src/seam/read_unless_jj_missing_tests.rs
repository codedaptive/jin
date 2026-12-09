//! Rows with a top that holds no `.jj`, so every read passes through. The jj-missing branch needs a `.jj` folder and a
//! PATH without jj: the ZIT integration::jj_missing_verb_tests proves it.
use super::read_unless_jj_missing::read_unless_jj_missing;
use runners::{ReadError, ReadErrorKind};
use std::path::Path;

/// A row: its name, the read, and the answer.
type Row = (&'static str, Result<u8, ReadError>, Result<u8, String>);

#[test]
fn read_unless_jj_missing_passes_the_read_through_outside_a_jj_folder() {
    let absent = "could not tell which paths are absent from the folder: jj: not found";
    let rows: [Row; 3] = [
        ("a read that worked", Ok(7), Ok(7)),
        ("another failure", Err(ReadError { kind: ReadErrorKind::Other, text: "other".into() }), Err("other".into())),
        (
            "the absent listing's failure with no .jj",
            Err(ReadError { kind: ReadErrorKind::AbsentListing, text: absent.into() }),
            Err(absent.into()),
        ),
    ];
    for (name, read, want) in rows {
        let top = Path::new("/nonexistent-top");
        let read_at = |at: &Path| {
            assert_eq!(at, top, "{name}: the read is of the top");
            read.clone()
        };
        assert_eq!(read_unless_jj_missing(top, read_at), Ok(want), "{name}");
    }
}
