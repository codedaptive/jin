// codechi:test zut
use crate::{parse_not_yet::parse_not_yet, status_gap::StatusGap::{Read, UnknownState}};
use cjin_ting::NotYetWhy::{Building, Queued};

#[test]
fn reads_index_build_state() {
    for (stdout, expected) in [
        (r#"{"indexBuild":"building","root":"/repo","message":"working"}"#, Ok(Some((Building, Read)))),
        (r#"{"indexBuild":"queued","root":"/repo","queuePlace":3,"message":"waiting"}"#, Ok(Some((Queued(3), Read)))),
        (r#"{"indexBuild":"queued","root":"/repo","queuePlace":0}"#, Ok(Some((Queued(0), Read)))),
        (r#"{"pending":0,"fresh":true}"#, Ok(None)),
        ("building", Ok(None)),
        ("", Ok(None)),
        (r#"{"indexBuild":"queued","root":"/repo"}"#, Ok(Some((Building, Read)))),
        (r#"{"indexBuild":"queued","root":"/repo","queuePlace":null}"#, Ok(Some((Building, Read)))),
        (r#"{"indexBuild":"queued","root":"/repo","queuePlace":-1}"#, Err(())),
        (r#"{"indexBuild":"queued","root":"/repo","queuePlace":"x"}"#, Err(())),
        (r#"{"indexBuild":"rebuilding","root":"/repo"}"#, Ok(Some((Building, UnknownState)))),
        (r#"{"indexBuild":7,"root":"/repo"}"#, Err(())),
        (r#"{"indexBuild":null,"pending":0}"#, Ok(None)),
    ] {
        assert_eq!(parse_not_yet(stdout, std::path::Path::new("/repo"), "status").map_err(|_| ()), expected, "{stdout:?}");
    }
}
