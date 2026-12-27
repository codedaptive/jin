// codechi:test zut
use crate::{status_gap::StatusGap::{Late, Read, Settled, UnknownState, Unread}, status_keys::status_keys};
use cjin_ting::{NotReady::{Failed, Incomplete, NotYet, Stale}, NotYetWhy::{Building, Queued}};
use serde_json::json;

#[test]
fn status_keys_in_priority_order() {
    let mut failures = Vec::new();
    for (status, expected) in [
        (json!({"indexSync":{"state":"building"},"rebuildInProgress":true,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":5}}), (Some((NotYet(Building), Read)), vec!["rebuildInProgress true".into(), "indexSync.state building".into()])),
        (json!({"layerBuild":{"state":"failed"},"rebuildInProgress":true,"pendingChanges":{"added":1,"modified":0,"removed":0}}), (Some((NotYet(Building), Read)), vec!["rebuildInProgress true".into(), "layerBuild.state failed".into()])),
        (json!({"layerBuild":{"state":"failed"},"indexJob":"rebuildingOrRemoving"}), (Some((NotYet(Building), Read)), vec!["indexJob rebuildingOrRemoving".into(), "layerBuild.state failed".into()])),
        (json!({"layerBuild":{"state":"failed"},"indexSync":{"state":"queued","queuePlace":2}}), (Some((NotYet(Queued(2)), Read)), vec!["indexSync.state queued".into(), "layerBuild.state failed".into()])),
        (json!({"indexSync":{"state":"building"},"rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":5}}), (Some((Stale("files needing reindexing: 5".into()), Read)), vec!["indexSync.state building".into()])),
        (json!({"indexSync":{"state":"building"},"rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0}}), (Some((Stale("reindex recommended".into()), Read)), vec!["indexSync.state building".into()])),
        (json!({"indexSync":{"state":"building"},"rebuildInProgress":false,"pendingChanges":{"added":1,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0}}), (Some((Stale("pending changes: 1 added, 0 modified, 0 removed".into()), Read)), vec!["indexSync.state building".into()])),
        (json!({"layerBuild":{"state":"building"},"rebuildInProgress":false,"pendingChanges":{"added":1,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}), (Some((Stale("pending changes: 1 added, 0 modified, 0 removed".into()), Read)), vec!["layerBuild.state building".into()])),
        (json!({"layerBuild":{"state":"building"},"indexSync":{"state":"running"},"rebuildInProgress":false,"pendingChanges":{"added":1,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}), (Some((NotYet(Building), Read)), vec!["indexSync.state running".into(), "layerBuild.state building".into()])),
        (json!({"layerBuild":{"state":"failed"},"rebuildInProgress":false,"pendingChanges":{"added":1,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}), (Some((Stale("pending changes: 1 added, 0 modified, 0 removed".into()), Read)), vec!["layerBuild.state failed".into()])),
        (json!({"layerBuild":{"state":"failed"},"rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":5}}), (Some((Stale("files needing reindexing: 5".into()), Read)), vec!["layerBuild.state failed".into()])),
        (json!({"layerBuild":{"state":"partial"},"rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0}}), (Some((Stale("reindex recommended".into()), Read)), vec!["layerBuild.state partial".into()])),
        (json!({"layerBuild":{"state":"partial"},"rebuildInProgress":true,"pendingChanges":{"added":1,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}), (Some((NotYet(Building), Read)), vec!["rebuildInProgress true".into(), "layerBuild.state partial".into()])),
        (json!({"layerBuild":{"state":"queued","queuePlace":7}}), (Some((NotYet(Queued(7)), Read)), vec!["layerBuild.state queued".into()])),
        (json!({"layerBuild":{"state":"queued"}}), (Some((NotYet(Building), Read)), vec!["layerBuild.state queued".into()])),
        (json!({"layerBuild":{"state":"queued","queuePlace":null}}), (Some((NotYet(Building), Read)), vec!["layerBuild.state queued".into()])),
        (json!({"layerBuild":{"state":"running"}}), (Some((NotYet(Building), Read)), vec!["layerBuild.state running".into()])),
        (json!({"layerBuild":{"state":"failed","message":"busy"},"indexSync":{"state":"running"}}),
            (Some((NotYet(Building), Read)), vec!["indexSync.state running".into(), "layerBuild.state failed".into()])),
        (json!({"layerBuild":{"state":"failed","error":"busy"}}), (Some((Failed("layer build failed".into()), Settled)), vec!["layerBuild.state failed".into()])),
        (json!({"layerBuild":{"state":"failed","message":"busy"}}), (Some((Failed("layer build failed: busy".into()), Settled)), vec!["layerBuild.state failed".into()])),
        (json!({"layerBuild":{"state":"built"}}), (None, vec![])),
        (json!({"layerBuild":{"state":"building"}}), (Some((NotYet(Building), UnknownState)), vec!["layerBuild.state building".into()])),
        (json!({"layerBuild":{}}), (Some((Incomplete("ccting status left out: layerBuild.state".into()), Unread)), vec![])),
        (json!({"layerBuild":{},"notReadInTime":null}), (Some((Incomplete("ccting status left out: layerBuild.state".into()), Unread)), vec![])),
        (json!({"initialized":true,"version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"indexSync":{"state":"building"}}), (Some((NotYet(Building), UnknownState)), vec!["indexSync.state building".into()])),
        (json!({"initialized":true,"version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":1,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"indexSync":{"state":"building"}}), (Some((Stale("pending changes: 1 added, 0 modified, 0 removed".into()), Read)), vec!["indexSync.state building".into()])),
        (json!({"initialized":true,"version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"indexSync":{"state":"building"},"indexJob":"rebuildingOrRemoving"}), (Some((NotYet(Building), Read)), vec!["indexJob rebuildingOrRemoving".into(), "indexSync.state building".into()])),
        (json!({"indexSync":null}), (None, vec![])),
        (json!({"indexSync":{}}), (Some((Incomplete("ccting status left out: indexSync.state".into()), Unread)), vec![])),
        (json!({"indexSync":{"state":null}}), (Some((Incomplete("ccting status left out: indexSync.state".into()), Unread)), vec![])),
        (json!({"layerBuild":{"state":"built"},"indexSync":{}}), (Some((Incomplete("ccting status left out: indexSync.state".into()), Unread)), vec![])),
        (json!({"layerBuild":{"state":"partial"},"indexSync":{}}), (Some((Incomplete("ccting status left out: indexSync.state".into()), Unread)), vec![])),
        (json!({"layerBuild":{"state":"running"},"indexSync":{}}), (Some((Incomplete("ccting status left out: indexSync.state".into()), Unread)), vec![])),
        (json!({"indexSync":{},"notReadInTime":["indexSync"]}), (Some((Incomplete("ccting status did not read in time: indexSync".into()), Late)), vec![])),
        (json!({"indexSync":{"state":null},"notReadInTime":["indexSync.state"]}), (Some((Incomplete("ccting status did not read in time: indexSync.state".into()), Late)), vec![])),
        (json!({"indexSync":{"state":5}}), (Some((Incomplete(r#"ccting status gave a state Jin does not know: {"indexSync":{"state":5}}"#.into()), Unread)), vec!["indexSync.state 5".into()])),
        (json!({"indexSync":"running"}), (Some((Incomplete(r#"ccting status gave a state Jin does not know: {"indexSync":"running"}"#.into()), Unread)), vec!["indexSync running".into()])),
        (json!({"layerBuild":{},"indexSync":{},"notReadInTime":["layerBuild"]}), (Some((Incomplete("ccting status left out: indexSync.state".into()), Unread)), vec![])),
        (json!({"layerBuild":{},"indexSync":{},"notReadInTime":["indexSync"]}), (Some((Incomplete("ccting status left out: layerBuild.state".into()), Unread)), vec![])),
        (json!({"layerBuild":{"state":null},"indexSync":{"state":"running"}}), (Some((Incomplete("ccting status left out: layerBuild.state".into()), Unread)), vec![])),
        (json!({"layerBuild":{},"notReadInTime":["state"]}), (Some((Incomplete("ccting status left out: layerBuild.state".into()), Unread)), vec![])),
        (json!({"layerBuild":{},"notReadInTime":["layerBuild"]}), (Some((Incomplete("ccting status did not read in time: layerBuild".into()), Late)), vec![])),
        (json!({"layerBuild":{"state":null},"notReadInTime":["layerBuild.state"]}), (Some((Incomplete("ccting status did not read in time: layerBuild.state".into()), Late)), vec![])),
        (json!({"layerBuild":{},"notReadInTime":5}), (Some((Incomplete(r#"ccting status gave a state Jin does not know: {"layerBuild":{},"notReadInTime":5}"#.into()), Unread)), vec![])),
        (json!({"layerBuild":{"state":5}}), (Some((Incomplete(r#"ccting status gave a state Jin does not know: {"layerBuild":{"state":5}}"#.into()), Unread)), vec!["layerBuild.state 5".into()])),
        (json!({"layerBuild":"built"}), (Some((Incomplete(r#"ccting status gave a state Jin does not know: {"layerBuild":"built"}"#.into()), Unread)), vec!["layerBuild built".into()])),
        (json!({"layerBuild":5}), (Some((Incomplete(r#"ccting status gave a state Jin does not know: {"layerBuild":5}"#.into()), Unread)), vec!["layerBuild 5".into()])),
        (json!({"layerBuild":{"queuePlace":-1,"state":"queued"}}), (Some((Incomplete(r#"ccting status gave a state Jin does not know: {"layerBuild":{"queuePlace":-1,"state":"queued"}}"#.into()), Unread)), vec![])),
        (json!({"layerBuild":{"queuePlace":2.5,"state":"queued"}}), (Some((Incomplete(r#"ccting status gave a state Jin does not know: {"layerBuild":{"queuePlace":2.5,"state":"queued"}}"#.into()), Unread)), vec![])),
        (json!({"layerBuild":{"queuePlace":2.0,"state":"queued"}}), (Some((Incomplete(r#"ccting status gave a state Jin does not know: {"layerBuild":{"queuePlace":2.0,"state":"queued"}}"#.into()), Unread)), vec![])),
        (json!({"layerBuild":{"queuePlace":"3","state":"queued"}}), (Some((Incomplete(r#"ccting status gave a state Jin does not know: {"layerBuild":{"queuePlace":"3","state":"queued"}}"#.into()), Unread)), vec![])),
        (json!({"indexSync":{"queuePlace":-1,"state":"queued"}}), (Some((Incomplete(r#"ccting status gave a state Jin does not know: {"indexSync":{"queuePlace":-1,"state":"queued"}}"#.into()), Unread)), vec![])),
        (json!({"indexSync":{"queuePlace":2.5,"state":"queued"}}), (Some((Incomplete(r#"ccting status gave a state Jin does not know: {"indexSync":{"queuePlace":2.5,"state":"queued"}}"#.into()), Unread)), vec![])),
        (json!({"indexSync":{"queuePlace":2.0,"state":"queued"}}), (Some((Incomplete(r#"ccting status gave a state Jin does not know: {"indexSync":{"queuePlace":2.0,"state":"queued"}}"#.into()), Unread)), vec![])),
        (json!({"indexSync":{"queuePlace":"3","state":"queued"}}), (Some((Incomplete(r#"ccting status gave a state Jin does not know: {"indexSync":{"queuePlace":"3","state":"queued"}}"#.into()), Unread)), vec![])),
        (json!({"layerBuild":{"queuePlace":2.5,"state":"running"}}), (Some((Incomplete(r#"ccting status gave a state Jin does not know: {"layerBuild":{"queuePlace":2.5,"state":"running"}}"#.into()), Unread)), vec![])),
        (json!({"layerBuild":{"queuePlace":2.5,"state":"failed"}}), (Some((Incomplete(r#"ccting status gave a state Jin does not know: {"layerBuild":{"queuePlace":2.5,"state":"failed"}}"#.into()), Unread)), vec![])),
        (json!({"layerBuild":{"queuePlace":2.5,"state":"partial"}}), (Some((Incomplete(r#"ccting status gave a state Jin does not know: {"layerBuild":{"queuePlace":2.5,"state":"partial"}}"#.into()), Unread)), vec![])),
        (json!({"layerBuild":{"queuePlace":2.5,"state":"built"}}), (Some((Incomplete(r#"ccting status gave a state Jin does not know: {"layerBuild":{"queuePlace":2.5,"state":"built"}}"#.into()), Unread)), vec![])),
        (json!({"indexSync":{"queuePlace":2.5,"state":"running"}}), (Some((Incomplete(r#"ccting status gave a state Jin does not know: {"indexSync":{"queuePlace":2.5,"state":"running"}}"#.into()), Unread)), vec![])),
        (json!({"layerBuild":{"state":"partial"}}), (Some((Incomplete("layer build partial".into()), Read)), vec!["layerBuild.state partial".into()])),
        (json!({"layerBuild":{"state":"partial","message":"x"}}), (Some((Incomplete("layer build partial: x".into()), Read)), vec!["layerBuild.state partial".into()])),
        (json!({"layerBuild":{"state":"partial"},"indexSync":{"state":"queued","queuePlace":2}}), (Some((NotYet(Queued(2)), Read)), vec!["indexSync.state queued".into(), "layerBuild.state partial".into()])),
        (json!({"layerBuild":{"state":"partial"},"indexSync":{"state":"running"}}), (Some((NotYet(Building), Read)), vec!["indexSync.state running".into(), "layerBuild.state partial".into()])),
        (json!({"layerBuild":{"state":"partial"},"indexJob":"rebuildingOrRemoving"}), (Some((NotYet(Building), Read)), vec!["indexJob rebuildingOrRemoving".into(), "layerBuild.state partial".into()])),
        (json!({"layerBuild":{"state":"partial"},"rebuildInProgress":true}), (Some((NotYet(Building), Read)), vec!["rebuildInProgress true".into(), "layerBuild.state partial".into()])),
        (json!({"layerBuild":{"state":"partial"},"index":{"state":"indexing"}}), (Some((NotYet(Building), Read)), vec!["index.state indexing".into(), "layerBuild.state partial".into()])),
        (json!({"layerBuild":{"state":"partial"},"rebuildInProgress":false,"index":{"state":"complete"}}), (Some((Incomplete("layer build partial".into()), Read)), vec!["layerBuild.state partial".into()])),
        (json!({"indexSync":{"state":"queued","queuePlace":3},"indexJob":"rebuildingOrRemoving"}), (Some((NotYet(Queued(3)), Read)), vec!["indexSync.state queued".into(), "indexJob rebuildingOrRemoving".into()])),
        (json!({"indexSync":{"state":"queued"}}), (Some((NotYet(Building), Read)), vec!["indexSync.state queued".into()])),
        (json!({"indexSync":{"state":"running"}}), (Some((NotYet(Building), Read)), vec!["indexSync.state running".into()])),
        (json!({"indexJob":"rebuildingOrRemoving"}), (Some((NotYet(Building), Read)), vec!["indexJob rebuildingOrRemoving".into()])),
        (json!({"rebuildInProgress":true,"index":{"state":"indexing"}}), (Some((NotYet(Building), Read)), vec!["rebuildInProgress true".into(), "index.state indexing".into()])),
        (json!({}), (None, vec![])),
    ] {
        let actual = status_keys(&status, &status.to_string(), &[]);
        if actual != expected {
            failures.push(format!("{status}: expected {expected:?}, got {actual:?}"));
        }
    }
    for (status, late, expected) in [
        (json!({"indexSync":{"state":"building"},"rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":5},"notReadInTime":["filesNeedingReindex"]}), vec!["filesNeedingReindex"], (Some((NotYet(Building), UnknownState)), vec!["indexSync.state building".into()])),
        (json!({"indexSync":{"state":"building"},"rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0},"notReadInTime":["reindexRecommended"]}), vec!["reindexRecommended"], (Some((NotYet(Building), UnknownState)), vec!["indexSync.state building".into()])),
        (json!({"indexSync":{"state":"building"},"rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":5},"notReadInTime":["rebuildInProgress"]}), vec!["rebuildInProgress"], (Some((Stale("files needing reindexing: 5".into()), Read)), vec!["indexSync.state building".into()])),
        (json!({"layerBuild":{"state":"partial"}}), vec!["pendingChanges"], (None, vec!["layerBuild.state partial".into()])),
        (json!({"layerBuild":{"state":"partial"},"rebuildInProgress":true}), vec!["filesNeedingReindex"], (Some((NotYet(Building), Read)), vec!["rebuildInProgress true".into(), "layerBuild.state partial".into()])),
        (json!({"layerBuild":{"state":"built"},"rebuildInProgress":false,"index":{"state":"indexing"}}), vec!["state"], (None, vec![])),
        (json!({"layerBuild":{"state":"partial"},"indexSync":{"state":"running"}}), vec!["state"], (Some((NotYet(Building), Read)), vec!["indexSync.state running".into(), "layerBuild.state partial".into()])),
        (json!({"indexSync":{"state":"building"},"pendingChanges":{"added":1,"modified":0,"removed":0}}), vec!["pendingChanges"], (Some((NotYet(Building), UnknownState)), vec!["indexSync.state building".into()])),
        (json!({"indexSync":{"state":"building"},"pendingChanges":{"added":1,"modified":0,"removed":0}}), vec!["state"], (Some((Stale("pending changes: 1 added, 0 modified, 0 removed".into()), Read)), vec!["indexSync.state building".into()])),
        (json!({"indexSync":{"state":"running"},"pendingChanges":{"added":1,"modified":0,"removed":0}}), vec![], (Some((NotYet(Building), Read)), vec!["indexSync.state running".into()])),
        (json!({"indexSync":{"state":"building"},"indexJob":"rebuildingOrRemoving","pendingChanges":{"added":1,"modified":0,"removed":0}}), vec![], (Some((NotYet(Building), Read)), vec!["indexJob rebuildingOrRemoving".into(), "indexSync.state building".into()])),
    ] {
        let actual = status_keys(&status, &status.to_string(), &late);
        if actual != expected {
            failures.push(format!("{status}, late {late:?}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
