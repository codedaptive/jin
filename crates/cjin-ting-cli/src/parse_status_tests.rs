// codechi:test zut
use crate::{parse_status::parse_status, status_gap::StatusGap};
use cjin_ting::{NotReady::*, NotYetWhy::{Building, Queued}};

#[test]
fn status_answers() {
    let clipped = format!("  {}é", "a".repeat(199));
    let mut failures = Vec::new();
    for (code, stdout, stderr, expected) in [
        (Some(0), r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":true,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":5},"indexSync":{"state":"building"}}"#, "", Err(NotYet(Building))),
        (Some(0), r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":1,"modified":0,"removed":0},"index":{"state":"failed","reindexRecommended":false,"filesNeedingReindex":0}}"#, "", Err(Stale("pending changes: 1 added, 0 modified, 0 removed".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"failed","reindexRecommended":false,"filesNeedingReindex":5}}"#, "", Err(Stale("files needing reindexing: 5".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"failed","reindexRecommended":true,"filesNeedingReindex":0}}"#, "", Err(Stale("reindex recommended".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"partial","reindexRecommended":false,"filesNeedingReindex":5}}"#, "", Err(Stale("files needing reindexing: 5".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0},"completeness":{"complete":false}}"#, "", Err(Stale("reindex recommended".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":true,"pendingChanges":{"added":1,"modified":0,"removed":0},"index":{"state":"failed","reindexRecommended":false,"filesNeedingReindex":0}}"#, "", Err(NotYet(Building))),
        (Some(1), r#"{"indexBuild":"building"}"#, "", Err(NotYet(Building))),
        (Some(1), r#"{"indexBuild":"queued"}"#, "", Err(NotYet(Building))),
        (Some(1), r#"{"indexBuild":"queued","queuePlace":"x"}"#, "", Err(Failed(
            r#"ccting answered an index build note Jin cannot read: {"indexBuild":"queued","queuePlace":"x"}"#.into()))),
        (Some(1), "", "Ting not initialized in /tmp", Err(NoIndex)),
        (Some(1), "", "Failed to get status: busy\n", Err(Failed("Failed to get status: busy".into()))),
        (Some(3), "", "", Err(Failed("ccting status exited 3 and printed nothing".into()))),
        (None, "", " ", Err(Failed("ccting status exited by a signal and printed nothing".into()))),
        (Some(0), clipped.as_str(), "", Err(PlainText("a".repeat(199)))),
        (Some(0), "  working\n", "", Err(PlainText("working".into()))),
        (Some(0), r#"{"initialized":false}"#, "", Err(NoIndex)),
        (Some(0), r#"{"initialized":true,"version":"1.0.0"}"#, "", Err(TooOld("1.0.0".into()))),
        (Some(0), "{}", "", Err(Incomplete("ccting status left out: initialized, version, rebuildInProgress, state, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":true,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}"#, "", Err(NotYet(Building))),
        (Some(0), r#"{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"indexing","reindexRecommended":false,"filesNeedingReindex":0}}"#, "", Err(NotYet(Building))),
        (Some(0), r#"{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"partial","reindexRecommended":false,"filesNeedingReindex":0}}"#, "", Err(Incomplete("index state partial".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"failed","reindexRecommended":false,"filesNeedingReindex":0}}"#, "", Err(Failed("index state failed".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"unknown","reindexRecommended":false,"filesNeedingReindex":0}}"#, "",
            Err(Incomplete(r#"ccting status gave a state Jin does not know: {"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"unknown","reindexRecommended":false,"filesNeedingReindex":0}}"#.into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"completeness":{"complete":false,"reasons":[{"kind":"gap","detail":"a.rs"},{"kind":"pending","detail":""}]}}"#, "",
            Err(Incomplete("gap: a.rs; pending".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"completeness":{}}"#, "",
            Err(Incomplete("completeness: {}".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"pendingChanges":{"added":1,"modified":2,"removed":3}}"#, "",
            Err(Stale("pending changes: 1 added, 2 modified, 3 removed".into()))),
        (Some(0), r#"{"initialized":true,"index":{"state":"complete"}}"#, "",
            Err(Incomplete("ccting status left out: version, rebuildInProgress, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.2","rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0},"pendingChanges":{"added":0,"modified":0,"removed":0}}"#, "",
            Err(Stale("reindex recommended".into()))),
        (Some(0), r#"{"initialized":true,"rebuildInProgress":false,"index":{"state":"complete"},"pendingChanges":{}}"#, "",
            Err(Incomplete("ccting status left out: version, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"rebuildInProgress":false,"index":{"state":"complete"},"pendingChanges":{"added":0,"modified":0}}"#, "",
            Err(Incomplete("ccting status left out: version, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"index":{"state":"complete"},"pendingChanges":{"added":0,"modified":0,"removed":0}}"#, "",
            Err(Incomplete("ccting status left out: version, rebuildInProgress, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}"#, "", Ok(())),
        (Some(0), r#"{"initialized":true,"version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"completeness":{"complete":true,"reasons":[]}}"#, "", Ok(())),
        (Some(0), r#"{"initialized":true,"version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false},"notReadInTime":["filesNeedingReindex"]}"#, "",
            Err(Incomplete("ccting status did not read in time: filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false}}"#, "",
            Err(Incomplete("ccting status left out: filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":5}}"#, "",
            Err(Stale("files needing reindexing: 5".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":5}}"#, "",
            Err(Stale("files needing reindexing: 5".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":"x"}}"#, "",
            Err(Incomplete(r#"ccting status gave a state Jin does not know: {"initialized":true,"version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":"x"}}"#.into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":"x"}}"#, "",
            Err(Incomplete(r#"ccting status gave a state Jin does not know: {"initialized":true,"version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":"x"}}"#.into()))),
        (Some(0), r#"{"initialized":true,"version":11,"pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}"#, "",
            Err(Incomplete(r#"ccting status gave a state Jin does not know: {"initialized":true,"version":11,"pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}"#.into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.4","projectPath":"/o/wo/a","indexPath":"/o/wo/a/.ccting","lastIndexed":"2026-12-19T04:16:09.415Z","pendingChanges":{"added":0,"modified":0,"removed":0},"worktreeMismatch":null,"rebuildInProgress":false,"index":{"builtWithVersion":"0.2.0","builtWithExtractionVersion":28,"currentExtractionVersion":28,"state":"complete"},"notReadInTime":["reindexRecommended","frameworksChangedSinceIndex","filesNeedingReindex","filesWithParseErrors"]}"#, "",
            Err(Incomplete("ccting status did not read in time: reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":[]}"#, "", Ok(())),
        (Some(0), r#"{"initialized":true,"version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":null}"#, "", Ok(())),
        (Some(0), r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":true}"#, "", Err(Incomplete("ccting status left out: state, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.6","index":{"state":"indexing"}}"#, "", Err(Incomplete("ccting status left out: rebuildInProgress, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.6","index":{"state":"partial"}}"#, "", Err(Incomplete("ccting status left out: rebuildInProgress, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.6","index":{"state":"unknown"}}"#, "", Err(Incomplete("ccting status left out: rebuildInProgress, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.6","index":{"state":"complete"},"completeness":{"complete":false}}"#, "", Err(Incomplete("ccting status left out: rebuildInProgress, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.6","layerBuild":{"state":"running"}}"#, "", Err(Incomplete("ccting status left out: rebuildInProgress, state, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.6","layerBuild":{"state":"queued","queuePlace":3},"notReadInTime":["rebuildInProgress","state","pendingChanges","reindexRecommended","filesNeedingReindex"]}"#, "", Err(NotYet(Queued(3)))),
        (Some(0), r#"{"initialized":true,"version":"1.1.4","projectPath":"/Users/claude/devlop/team-jin/zwt/edges","indexPath":"/Users/claude/devlop/team-jin/zwt/edges/.ccting","lastIndexed":"2026-12-19T04:16:09.415Z","dbSizeBytes":38707200,"walSizeBytes":0,"journalMode":"wal","pendingChanges":{"added":0,"modified":0,"removed":0},"worktreeMismatch":null,"rebuildInProgress":false,"index":{"builtWithVersion":"0.2.0","builtWithExtractionVersion":28,"currentExtractionVersion":28,"reindexRecommended":false,"frameworksChangedSinceIndex":null,"state":"complete","filesNeedingReindex":0,"filesWithParseErrors":0},"notReadInTime":["fileCount","nodeCount","edgeCount","nodesByKind","languages","filesByLanguage","parsedFilesByLanguage","unparsedLanguages","pendingRefs"],"indexState":[{"folder":"/Users/claude/devlop/team-jin/zwt/edges","revision":"d6790afcd7ee65406a84a34d9d81d4ef6610ac58","writes":2}],"layerBuild":{"state":"queued","queuePlace":11}}"#, "", Err(NotYet(Queued(11)))),
        (Some(0), r#"{"initialized":true,"version":"1.1.4","projectPath":"/w/a","indexPath":"/w/a/.ccting","layerBuild":{"state":"queued","queuePlace":163}}"#, "",
            Err(Incomplete("ccting status left out: rebuildInProgress, state, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.4","projectPath":"/w/a","indexPath":"/w/a/.ccting","layerBuild":{"state":"building"}}"#, "",
            Err(Incomplete("ccting status left out: rebuildInProgress, state, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{}}"#, "",
            Err(Incomplete("ccting status left out: layerBuild.state".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":null},"indexSync":{"state":"running"}}"#, "",
            Err(Incomplete("ccting status left out: layerBuild.state".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{},"notReadInTime":["layerBuild.state"]}"#, "",
            Err(Incomplete("ccting status did not read in time: layerBuild.state".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":null},"notReadInTime":["layerBuild"]}"#, "",
            Err(Incomplete("ccting status did not read in time: layerBuild".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{},"notReadInTime":["layerBuild","layerBuild.state"]}"#, "",
            Err(Incomplete("ccting status did not read in time: layerBuild, layerBuild.state".into()))),
        (Some(0), r#"{"layerBuild":{"state":5}}"#, "", Err(Incomplete("ccting status left out: initialized, version, rebuildInProgress, state, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"layerBuild":{"state":true}}"#, "", Err(Incomplete("ccting status left out: initialized, version, rebuildInProgress, state, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"layerBuild":"built"}"#, "", Err(Incomplete("ccting status left out: initialized, version, rebuildInProgress, state, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"layerBuild":5}"#, "", Err(Incomplete("ccting status left out: initialized, version, rebuildInProgress, state, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"layerBuild":{},"notReadInTime":"layerBuild"}"#, "", Err(Incomplete(r#"ccting status gave a state Jin does not know: {"layerBuild":{},"notReadInTime":"layerBuild"}"#.into()))),
        (Some(0), r#"{"layerBuild":{},"notReadInTime":[5]}"#, "", Err(Incomplete(r#"ccting status gave a state Jin does not know: {"layerBuild":{},"notReadInTime":[5]}"#.into()))),
        (Some(0), r#"{"layerBuild":{"state":"queued","queuePlace":2.5}}"#, "", Err(Incomplete("ccting status left out: initialized, version, rebuildInProgress, state, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"failed"}}"#, "", Err(Failed("layer build failed".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.6","layerBuild":{"state":"built"},"pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}"#, "", Ok(())),
        (Some(0), r#"{"initialized":true,"version":"1.1.6","layerBuild":{"state":"partial"},"pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}"#, "", Err(Incomplete("layer build partial".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.4","projectPath":"/w/a","indexPath":"/w/a/.ccting"}"#, "",
            Err(Incomplete("ccting status left out: rebuildInProgress, state, pendingChanges, reindexRecommended, filesNeedingReindex".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.4","projectPath":"/o/wo/a","indexPath":"/o/wo/a/.ccting","lastIndexed":"2026-12-19T04:16:09.415Z","worktreeMismatch":null,"rebuildInProgress":false,"index":{"builtWithVersion":"0.2.0","builtWithExtractionVersion":28,"currentExtractionVersion":28,"state":"complete"},"notReadInTime":["reindexRecommended","frameworksChangedSinceIndex","filesNeedingReindex","filesWithParseErrors"]}"#, "",
            Err(Incomplete("ccting status did not read in time: reindexRecommended, filesNeedingReindex; left out: pendingChanges".into()))),
        (Some(0), r#"{"initialized":true,"version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":"x"}"#, "",
            Err(Incomplete(r#"ccting status gave a state Jin does not know: {"initialized":true,"version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"n"#.into()))),
    ] {
        let actual = parse_status(code, stdout, stderr).0;
        if actual != expected {
            failures.push(format!("{stdout} {stderr}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn status_names_its_gap() {
    let mut failures = Vec::new();
    for (stdout, expected) in [
        (r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":5},"indexSync":{"state":"building"}}"#, StatusGap::Read),
        (r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"failed","reindexRecommended":false,"filesNeedingReindex":0}}"#, StatusGap::Settled),
        (r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"failed"}}"#, StatusGap::Settled),
        (r#"{"initialized":true,"version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false},"notReadInTime":["filesNeedingReindex"]}"#, StatusGap::Late),
        (r#"{"initialized":true,"version":"1.1.4","projectPath":"/o/wo/a","indexPath":"/o/wo/a/.ccting","lastIndexed":"2026-12-19T04:16:09.415Z","pendingChanges":{"added":0,"modified":0,"removed":0},"worktreeMismatch":null,"rebuildInProgress":false,"index":{"builtWithVersion":"0.2.0","builtWithExtractionVersion":28,"currentExtractionVersion":28,"state":"complete"},"notReadInTime":["reindexRecommended","frameworksChangedSinceIndex","filesNeedingReindex","filesWithParseErrors"]}"#, StatusGap::Late),
        (r#"{"initialized":true,"version":"1.1.4","projectPath":"/o/wo/a","indexPath":"/o/wo/a/.ccting","lastIndexed":"2026-12-19T04:16:09.415Z","worktreeMismatch":null,"rebuildInProgress":false,"index":{"builtWithVersion":"0.2.0","builtWithExtractionVersion":28,"currentExtractionVersion":28,"state":"complete"},"notReadInTime":["reindexRecommended","frameworksChangedSinceIndex","filesNeedingReindex","filesWithParseErrors"]}"#, StatusGap::Unread),
        (r#"{"initialized":true,"version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false}}"#, StatusGap::Unread),
        (r#"{"initialized":true,"version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}"#, StatusGap::Read),
        (r#"{"initialized":true,"version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":[]}"#, StatusGap::Read),
        (r#"{"initialized":true,"version":"1.1.2","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":["filesNeedingReindex"]}"#, StatusGap::Late),
        (r#"{"initialized":true,"version":"1.1.2","rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":["pendingChanges"]}"#, StatusGap::Late),
        (r#"{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"partial","reindexRecommended":false,"filesNeedingReindex":0}}"#, StatusGap::Read),
        (r#"{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"completeness":{"complete":false,"reasons":[{"kind":"gap","detail":"a.rs"},{"kind":"pending","detail":""}]}}"#, StatusGap::Read),
        (r#"{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"unknown","reindexRecommended":false,"filesNeedingReindex":0}}"#, StatusGap::UnknownState),
        (r#"{"initialized":true,"index":{"state":5}}"#, StatusGap::Unread),
        (r#"{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{}}"#, StatusGap::Unread),
        (r#"{"initialized":true,"version":"1.1.6","pendingChanges":{"added":0,"modified":0,"removed":0},"rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{},"notReadInTime":["layerBuild.state"]}"#, StatusGap::Late),
        (r#"{"layerBuild":{"state":5}}"#, StatusGap::Unread),
        (r#"{"layerBuild":{"state":"queued","queuePlace":2.5}}"#, StatusGap::Unread),
        (r#"{"initialized":true,"version":"1.1.6","layerBuild":{"state":"building"}}"#, StatusGap::Unread),
        (r#"{"initialized":true,"version":"1.1.6","layerBuild":{"state":"running"}}"#, StatusGap::Unread),
        (r#"{"initialized":true,"version":"1.1.6","layerBuild":{"state":"queued","queuePlace":163}}"#, StatusGap::Unread),
        (r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":true}"#, StatusGap::Unread),
        (r#"{"initialized":true,"version":"1.1.6","index":{"state":"indexing"}}"#, StatusGap::Unread),
        (r#"{"initialized":true,"index":{"state":"partial"}}"#, StatusGap::Unread),
        (r#"{"initialized":true,"index":{"state":"unknown"}}"#, StatusGap::Unread),
        (r#"{"initialized":true,"index":{"state":"complete"},"completeness":{"complete":false}}"#, StatusGap::Unread),
        (r#"{"indexBuild":"rebuilding"}"#, StatusGap::UnknownState),
        (r#"{"indexBuild":"queued"}"#, StatusGap::Read),
        (r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"pendingChanges":{"added":1,"modified":2,"removed":3}}"#, StatusGap::Read),
    ] {
        let actual = parse_status(Some(0), stdout, "").1;
        if actual != expected {
            failures.push(format!("{stdout}: expected {expected:?}, got {actual:?}"));
        }
    }
    for (stdout, expected) in [
        (r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":true,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":5},"indexSync":{"state":"building"}}"#, (Err(NotYet(Building)), StatusGap::Read)),
        (r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":1,"modified":0,"removed":0},"index":{"state":"building","reindexRecommended":false,"filesNeedingReindex":0}}"#, (Err(Stale("pending changes: 1 added, 0 modified, 0 removed".into())), StatusGap::Read)),
        (r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":5},"notReadInTime":["pendingChanges"]}"#, (Err(Stale("files needing reindexing: 5".into())), StatusGap::Read)),
        (r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false},"layerBuild":{"state":"partial"},"notReadInTime":["filesNeedingReindex"]}"#, (Err(Incomplete("ccting status did not read in time: filesNeedingReindex".into())), StatusGap::Late)),
        (r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":true,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false},"layerBuild":{"state":"partial"},"notReadInTime":["filesNeedingReindex"]}"#, (Err(NotYet(Building)), StatusGap::Read)),
        (r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":1,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false},"layerBuild":{"state":"partial"},"notReadInTime":["filesNeedingReindex"]}"#, (Err(Stale("pending changes: 1 added, 0 modified, 0 removed".into())), StatusGap::Read)),
        (r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":1,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"layerBuild":{"state":"built"},"indexSync":{"state":"building"}}"#, (Err(Stale("pending changes: 0 added, 1 modified, 0 removed".into())), StatusGap::Read)),
        (r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"indexSync":{"state":"building"}}"#, (Err(NotYet(Building)), StatusGap::UnknownState)),
        (r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":1,"modified":0,"removed":0},"index":{"state":"partial","reindexRecommended":false,"filesNeedingReindex":0},"completeness":{"complete":false},"indexSync":{"state":"building"}}"#, (Err(Stale("pending changes: 1 added, 0 modified, 0 removed".into())), StatusGap::Read)),
        (r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":1,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":["pendingChanges"]}"#, (Err(Incomplete("ccting status did not read in time: pendingChanges".into())), StatusGap::Late)),
        (r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":1,"modified":0,"removed":0},"index":{"state":"partial","filesNeedingReindex":0},"notReadInTime":["reindexRecommended"]}"#, (Err(Stale("pending changes: 1 added, 0 modified, 0 removed".into())), StatusGap::Read)),
        (r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":false,"index":{"state":"partial","reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":["pendingChanges"]}"#, (Err(Incomplete("ccting status did not read in time: pendingChanges".into())), StatusGap::Late)),
        (r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":false,"index":{"state":"failed","reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":["pendingChanges"]}"#, (Err(Incomplete("ccting status did not read in time: pendingChanges".into())), StatusGap::Late)),
        (r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":false,"index":{"state":"indexing","reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":["pendingChanges"]}"#, (Err(NotYet(Building)), StatusGap::Read)),
        (r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":false,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"completeness":{"complete":false,"reasons":[{"kind":"gap","detail":"a.rs"}]},"notReadInTime":["pendingChanges"]}"#, (Err(Incomplete("ccting status did not read in time: pendingChanges".into())), StatusGap::Late)),
        (r#"{"initialized":true,"version":"1.1.6","rebuildInProgress":true,"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"notReadInTime":["pendingChanges"]}"#, (Err(NotYet(Building)), StatusGap::Read)),
    ] {
        let actual = parse_status(Some(0), stdout, "");
        if actual != expected {
            failures.push(format!("{stdout}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
