// codechi:test zut
use crate::parse_status::parse_status;
use cjin_ting::{NotReady::*, NotYetWhy::Building};

#[test]
fn status_answers() {
    let clipped = format!("  {}é", "a".repeat(199));
    for (code, stdout, stderr, expected) in [
        (Some(1), r#"{"indexBuild":"building"}"#, "", Err(NotYet(Building))),
        (Some(1), r#"{"indexBuild":"queued"}"#, "", Err(Failed(
            r#"ccting answered an index build note Jin cannot read: {"indexBuild":"queued"}"#.into()))),
        (Some(1), "", "Ting not initialized in /tmp", Err(NoIndex)),
        (Some(1), "", "Failed to get status: busy\n", Err(Failed("Failed to get status: busy".into()))),
        (Some(3), "", "", Err(Failed("ccting status exited 3 and printed nothing".into()))),
        (None, "", " ", Err(Failed("ccting status exited by a signal and printed nothing".into()))),
        (Some(0), clipped.as_str(), "", Err(PlainText("a".repeat(199)))),
        (Some(0), "  working\n", "", Err(PlainText("working".into()))),
        (Some(0), r#"{"initialized":false}"#, "", Err(NoIndex)),
        (Some(0), r#"{"initialized":true,"version":"1.0.0"}"#, "", Err(TooOld("1.0.0".into()))),
        (Some(0), "{}", "", Err(Failed("unrecognised status: {}".into()))),
        (Some(0), r#"{"initialized":true,"rebuildInProgress":true}"#, "", Err(NotYet(Building))),
        (Some(0), r#"{"initialized":true,"index":{"state":"indexing"}}"#, "", Err(NotYet(Building))),
        (Some(0), r#"{"initialized":true,"index":{"state":"partial"}}"#, "", Err(Incomplete("index state partial".into()))),
        (Some(0), r#"{"initialized":true,"index":{"state":"failed"}}"#, "", Err(Failed("index state failed".into()))),
        (Some(0), r#"{"initialized":true,"index":{"state":"unknown"}}"#, "",
            Err(Failed(r#"unrecognised status: {"initialized":true,"index":{"state":"unknown"}}"#.into()))),
        (Some(0), r#"{"initialized":true,"index":{"state":"complete"},"completeness":{"reasons":[{"kind":"gap","detail":"a.rs"},{"kind":"pending","detail":""}]}}"#, "",
            Err(Incomplete("gap: a.rs; pending".into()))),
        (Some(0), r#"{"initialized":true,"index":{"state":"complete"},"completeness":{}}"#, "",
            Err(Incomplete("completeness: {}".into()))),
        (Some(0), r#"{"initialized":true,"index":{"state":"complete"},"pendingChanges":{"added":1,"modified":2,"removed":3}}"#, "",
            Err(Stale("pending changes: 1 added, 2 modified, 3 removed".into()))),
        (Some(0), r#"{"initialized":true,"index":{"state":"complete"}}"#, "",
            Err(Failed(r#"unrecognised status: {"initialized":true,"index":{"state":"complete"}}"#.into()))),
        (Some(0), r#"{"initialized":true,"index":{"state":"complete","reindexRecommended":true},"pendingChanges":{"added":0,"modified":0,"removed":0}}"#, "",
            Err(Stale("reindex recommended".into()))),
        (Some(0), r#"{"initialized":true,"rebuildInProgress":false,"index":{"state":"complete"},"pendingChanges":{}}"#, "",
            Err(Failed(r#"unrecognised status: {"initialized":true,"rebuildInProgress":false,"index":{"state":"complete"},"pendingChanges":{}}"#.into()))),
        (Some(0), r#"{"initialized":true,"rebuildInProgress":false,"index":{"state":"complete"},"pendingChanges":{"added":0,"modified":0}}"#, "",
            Err(Failed(r#"unrecognised status: {"initialized":true,"rebuildInProgress":false,"index":{"state":"complete"},"pendingChanges":{"added":0,"modified":0}}"#.into()))),
        (Some(0), r#"{"initialized":true,"index":{"state":"complete"},"pendingChanges":{"added":0,"modified":0,"removed":0}}"#, "",
            Err(Failed(r#"unrecognised status: {"initialized":true,"index":{"state":"complete"},"pendingChanges":{"added":0,"modified":0,"removed":0}}"#.into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}"#, "", Ok(())),
    ] {
        assert_eq!(parse_status(code, stdout, stderr), expected, "{stdout} {stderr}");
    }
}
