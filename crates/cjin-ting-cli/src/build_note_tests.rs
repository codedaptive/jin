// codechi:test zut
use crate::build_note::build_note;
use cjin_ting::{NotReady, NotYetWhy, TingError};
use std::path::Path;

#[test]
fn reads_a_build_note_for_this_folder_only() {
    for (stdout, expected) in [
        (r#"{"pending":0,"fresh":true}"#, Ok(None)),
        (r#"{"indexBuild":"building","root":"/repo"}"#, Ok(Some(NotYetWhy::Building))),
        (r#"{"indexBuild":"building","root":"/elsewhere"}"#, Err(TingError::NoIndex("/repo".into()))),
        (r#"{"indexBuild":"building"}"#, Err(TingError::NotReady(NotReady::Incomplete("ccting checkpoint left out: root".into())))),
    ] {
        assert_eq!(build_note(stdout, Path::new("/repo"), "checkpoint"), expected, "{stdout}");
    }
}
