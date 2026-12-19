// codechi:test zut
use crate::parse_not_yet::parse_not_yet;
use cjin_ting::NotYetWhy::{Building, Queued};

#[test]
fn reads_index_build_state() {
    for (stdout, expected) in [
        (r#"{"indexBuild":"building","root":"/repo","message":"working"}"#, Ok(Some(Building))),
        (r#"{"indexBuild":"queued","root":"/repo","queuePlace":3,"message":"waiting"}"#, Ok(Some(Queued(3)))),
        (r#"{"indexBuild":"queued","queuePlace":0}"#, Ok(Some(Queued(0)))),
        (r#"{"pending":0,"fresh":true}"#, Ok(None)),
        ("building", Ok(None)),
        ("", Ok(None)),
        (r#"{"indexBuild":"queued","root":"/repo"}"#, Err(())),
        (r#"{"indexBuild":"queued","queuePlace":-1}"#, Err(())),
        (r#"{"indexBuild":"rebuilding","root":"/repo"}"#, Err(())),
        (r#"{"indexBuild":7}"#, Err(())),
    ] {
        assert_eq!(parse_not_yet(stdout).map_err(|_| ()), expected, "{stdout:?}");
    }
}
