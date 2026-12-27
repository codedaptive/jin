// codechi:test zut
use crate::{status_gap::StatusGap::{Late, Read, Settled, UnknownState, Unread}, status_keys::status_keys};
use cjin_ting::{NotReady::{Failed, Incomplete, NotYet, Stale}, NotYetWhy::{Building, Queued}};
use serde_json::json;

#[test]
fn status_keys_in_priority_order() {
    let mut failures = Vec::new();
    for (status, expected) in [
        (json!({"indexSync":{"state":"building"},"rebuildInProgress":true,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":5}}), Some((NotYet(Building), Read))),
        (json!({"layerBuild":{"state":"failed"},"rebuildInProgress":true,"pendingChanges":{"added":1,"modified":0,"removed":0}}), Some((NotYet(Building), Read))),
        (json!({"layerBuild":{"state":"failed"},"indexJob":"rebuildingOrRemoving"}), Some((NotYet(Building), Read))),
        (json!({"layerBuild":{"state":"failed"},"indexSync":{"state":"queued","queuePlace":2}}), Some((NotYet(Queued(2)), Read))),
        (json!({"indexSync":{"state":"building"},"rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":5}}), Some((Stale("files needing reindexing: 5".into()), Read))),
        (json!({"indexSync":{"state":"building"},"rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0}}), Some((Stale("reindex recommended".into()), Read))),
        (json!({"indexSync":{"state":"building"},"rebuildInProgress":false,"pendingChanges":{"added":1,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0}}), Some((Stale("pending changes: 1 added, 0 modified, 0 removed".into()), Read))),
        (json!({"layerBuild":{"state":"building"},"rebuildInProgress":false,"pendingChanges":{"added":1,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}), Some((Stale("pending changes: 1 added, 0 modified, 0 removed".into()), Read))),
        (json!({"layerBuild":{"state":"building"},"indexSync":{"state":"running"},"rebuildInProgress":false,"pendingChanges":{"added":1,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}), Some((NotYet(Building), Read))),
        (json!({"layerBuild":{"state":"failed"},"rebuildInProgress":false,"pendingChanges":{"added":1,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}), Some((Stale("pending changes: 1 added, 0 modified, 0 removed".into()), Read))),
        (json!({"layerBuild":{"state":"failed"},"rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":5}}), Some((Stale("files needing reindexing: 5".into()), Read))),
        (json!({"layerBuild":{"state":"partial"},"rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0}}), Some((Stale("reindex recommended".into()), Read))),
        (json!({"layerBuild":{"state":"partial"},"rebuildInProgress":true,"pendingChanges":{"added":1,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0}}), Some((NotYet(Building), Read))),
        (json!({"layerBuild":{"state":"queued","queuePlace":7}}), Some((NotYet(Queued(7)), Read))),
        (json!({"layerBuild":{"state":"queued"}}), Some((NotYet(Building), Read))),
        (json!({"layerBuild":{"state":"queued","queuePlace":null}}), Some((NotYet(Building), Read))),
        (json!({"layerBuild":{"state":"running"}}), Some((NotYet(Building), Read))),
        (json!({"layerBuild":{"state":"failed","message":"busy"},"indexSync":{"state":"running"}}),
            Some((NotYet(Building), Read))),
        (json!({"layerBuild":{"state":"failed","error":"busy"}}), Some((Failed("layer build failed".into()), Settled))),
        (json!({"layerBuild":{"state":"failed","message":"busy"}}), Some((Failed("layer build failed: busy".into()), Settled))),
        (json!({"layerBuild":{"state":"built"}}), None),
        (json!({"layerBuild":{"state":"building"}}), Some((NotYet(Building), UnknownState))),
        (json!({"layerBuild":{}}), Some((Incomplete("ccting status left out: layerBuild.state".into()), Unread))),
        (json!({"layerBuild":{},"notReadInTime":null}), Some((Incomplete("ccting status left out: layerBuild.state".into()), Unread))),
        (json!({"initialized":true,"version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"indexSync":{"state":"building"}}), Some((NotYet(Building), UnknownState))),
        (json!({"initialized":true,"version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":1,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"indexSync":{"state":"building"}}), Some((Stale("pending changes: 1 added, 0 modified, 0 removed".into()), Read))),
        (json!({"initialized":true,"version":"1.1.6","rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":0},"indexSync":{"state":"building"},"indexJob":"rebuildingOrRemoving"}), Some((NotYet(Building), Read))),
        (json!({"indexSync":null}), None),
        (json!({"indexSync":{}}), Some((Incomplete("ccting status left out: indexSync.state".into()), Unread))),
        (json!({"indexSync":{"state":null}}), Some((Incomplete("ccting status left out: indexSync.state".into()), Unread))),
        (json!({"layerBuild":{"state":"built"},"indexSync":{}}), Some((Incomplete("ccting status left out: indexSync.state".into()), Unread))),
        (json!({"layerBuild":{"state":"partial"},"indexSync":{}}), Some((Incomplete("ccting status left out: indexSync.state".into()), Unread))),
        (json!({"layerBuild":{"state":"running"},"indexSync":{}}), Some((Incomplete("ccting status left out: indexSync.state".into()), Unread))),
        (json!({"indexSync":{},"notReadInTime":["indexSync"]}), Some((Incomplete("ccting status did not read in time: indexSync".into()), Late))),
        (json!({"indexSync":{"state":null},"notReadInTime":["indexSync.state"]}), Some((Incomplete("ccting status did not read in time: indexSync.state".into()), Late))),
        (json!({"indexSync":{"state":5}}), Some((Incomplete(r#"ccting status gave a state Jin does not know: {"indexSync":{"state":5}}"#.into()), Unread))),
        (json!({"indexSync":"running"}), Some((Incomplete(r#"ccting status gave a state Jin does not know: {"indexSync":"running"}"#.into()), Unread))),
        (json!({"layerBuild":{},"indexSync":{},"notReadInTime":["layerBuild"]}), Some((Incomplete("ccting status left out: indexSync.state".into()), Unread))),
        (json!({"layerBuild":{},"indexSync":{},"notReadInTime":["indexSync"]}), Some((Incomplete("ccting status left out: layerBuild.state".into()), Unread))),
        (json!({"layerBuild":{"state":null},"indexSync":{"state":"running"}}), Some((Incomplete("ccting status left out: layerBuild.state".into()), Unread))),
        (json!({"layerBuild":{},"notReadInTime":["state"]}), Some((Incomplete("ccting status left out: layerBuild.state".into()), Unread))),
        (json!({"layerBuild":{},"notReadInTime":["layerBuild"]}), Some((Incomplete("ccting status did not read in time: layerBuild".into()), Late))),
        (json!({"layerBuild":{"state":null},"notReadInTime":["layerBuild.state"]}), Some((Incomplete("ccting status did not read in time: layerBuild.state".into()), Late))),
        (json!({"layerBuild":{},"notReadInTime":5}), Some((Incomplete(r#"ccting status gave a state Jin does not know: {"layerBuild":{},"notReadInTime":5}"#.into()), Unread))),
        (json!({"layerBuild":{"state":5}}), Some((Incomplete(r#"ccting status gave a state Jin does not know: {"layerBuild":{"state":5}}"#.into()), Unread))),
        (json!({"layerBuild":"built"}), Some((Incomplete(r#"ccting status gave a state Jin does not know: {"layerBuild":"built"}"#.into()), Unread))),
        (json!({"layerBuild":5}), Some((Incomplete(r#"ccting status gave a state Jin does not know: {"layerBuild":5}"#.into()), Unread))),
        (json!({"layerBuild":{"queuePlace":-1,"state":"queued"}}), Some((Incomplete(r#"ccting status gave a state Jin does not know: {"layerBuild":{"queuePlace":-1,"state":"queued"}}"#.into()), Unread))),
        (json!({"layerBuild":{"queuePlace":2.5,"state":"queued"}}), Some((Incomplete(r#"ccting status gave a state Jin does not know: {"layerBuild":{"queuePlace":2.5,"state":"queued"}}"#.into()), Unread))),
        (json!({"layerBuild":{"queuePlace":2.0,"state":"queued"}}), Some((Incomplete(r#"ccting status gave a state Jin does not know: {"layerBuild":{"queuePlace":2.0,"state":"queued"}}"#.into()), Unread))),
        (json!({"layerBuild":{"queuePlace":"3","state":"queued"}}), Some((Incomplete(r#"ccting status gave a state Jin does not know: {"layerBuild":{"queuePlace":"3","state":"queued"}}"#.into()), Unread))),
        (json!({"indexSync":{"queuePlace":-1,"state":"queued"}}), Some((Incomplete(r#"ccting status gave a state Jin does not know: {"indexSync":{"queuePlace":-1,"state":"queued"}}"#.into()), Unread))),
        (json!({"indexSync":{"queuePlace":2.5,"state":"queued"}}), Some((Incomplete(r#"ccting status gave a state Jin does not know: {"indexSync":{"queuePlace":2.5,"state":"queued"}}"#.into()), Unread))),
        (json!({"indexSync":{"queuePlace":2.0,"state":"queued"}}), Some((Incomplete(r#"ccting status gave a state Jin does not know: {"indexSync":{"queuePlace":2.0,"state":"queued"}}"#.into()), Unread))),
        (json!({"indexSync":{"queuePlace":"3","state":"queued"}}), Some((Incomplete(r#"ccting status gave a state Jin does not know: {"indexSync":{"queuePlace":"3","state":"queued"}}"#.into()), Unread))),
        (json!({"layerBuild":{"queuePlace":2.5,"state":"running"}}), Some((Incomplete(r#"ccting status gave a state Jin does not know: {"layerBuild":{"queuePlace":2.5,"state":"running"}}"#.into()), Unread))),
        (json!({"layerBuild":{"queuePlace":2.5,"state":"failed"}}), Some((Incomplete(r#"ccting status gave a state Jin does not know: {"layerBuild":{"queuePlace":2.5,"state":"failed"}}"#.into()), Unread))),
        (json!({"layerBuild":{"queuePlace":2.5,"state":"partial"}}), Some((Incomplete(r#"ccting status gave a state Jin does not know: {"layerBuild":{"queuePlace":2.5,"state":"partial"}}"#.into()), Unread))),
        (json!({"layerBuild":{"queuePlace":2.5,"state":"built"}}), Some((Incomplete(r#"ccting status gave a state Jin does not know: {"layerBuild":{"queuePlace":2.5,"state":"built"}}"#.into()), Unread))),
        (json!({"indexSync":{"queuePlace":2.5,"state":"running"}}), Some((Incomplete(r#"ccting status gave a state Jin does not know: {"indexSync":{"queuePlace":2.5,"state":"running"}}"#.into()), Unread))),
        (json!({"layerBuild":{"state":"partial"}}), Some((Incomplete("layer build partial".into()), Read))),
        (json!({"layerBuild":{"state":"partial","message":"x"}}), Some((Incomplete("layer build partial: x".into()), Read))),
        (json!({"layerBuild":{"state":"partial"},"indexSync":{"state":"queued","queuePlace":2}}), Some((NotYet(Queued(2)), Read))),
        (json!({"layerBuild":{"state":"partial"},"indexSync":{"state":"running"}}), Some((NotYet(Building), Read))),
        (json!({"layerBuild":{"state":"partial"},"indexJob":"rebuildingOrRemoving"}), Some((NotYet(Building), Read))),
        (json!({"layerBuild":{"state":"partial"},"rebuildInProgress":true}), Some((NotYet(Building), Read))),
        (json!({"layerBuild":{"state":"partial"},"index":{"state":"indexing"}}), Some((NotYet(Building), Read))),
        (json!({"layerBuild":{"state":"partial"},"rebuildInProgress":false,"index":{"state":"complete"}}), Some((Incomplete("layer build partial".into()), Read))),
        (json!({"indexSync":{"state":"queued","queuePlace":3},"indexJob":"rebuildingOrRemoving"}), Some((NotYet(Queued(3)), Read))),
        (json!({"indexSync":{"state":"queued"}}), Some((NotYet(Building), Read))),
        (json!({"indexSync":{"state":"running"}}), Some((NotYet(Building), Read))),
        (json!({"indexJob":"rebuildingOrRemoving"}), Some((NotYet(Building), Read))),
        (json!({}), None),
    ] {
        let actual = status_keys(&status, &status.to_string(), &[]);
        if actual != expected {
            failures.push(format!("{status}: expected {expected:?}, got {actual:?}"));
        }
    }
    for (status, late, expected) in [
        (json!({"indexSync":{"state":"building"},"rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":5},"notReadInTime":["filesNeedingReindex"]}), vec!["filesNeedingReindex"], Some((NotYet(Building), UnknownState))),
        (json!({"indexSync":{"state":"building"},"rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":true,"filesNeedingReindex":0},"notReadInTime":["reindexRecommended"]}), vec!["reindexRecommended"], Some((NotYet(Building), UnknownState))),
        (json!({"indexSync":{"state":"building"},"rebuildInProgress":false,"pendingChanges":{"added":0,"modified":0,"removed":0},"index":{"state":"complete","reindexRecommended":false,"filesNeedingReindex":5},"notReadInTime":["rebuildInProgress"]}), vec!["rebuildInProgress"], Some((Stale("files needing reindexing: 5".into()), Read))),
        (json!({"layerBuild":{"state":"partial"}}), vec!["pendingChanges"], None),
        (json!({"layerBuild":{"state":"partial"},"rebuildInProgress":true}), vec!["filesNeedingReindex"], Some((NotYet(Building), Read))),
        (json!({"layerBuild":{"state":"built"},"rebuildInProgress":false,"index":{"state":"indexing"}}), vec!["state"], None),
        (json!({"layerBuild":{"state":"partial"},"indexSync":{"state":"running"}}), vec!["state"], Some((NotYet(Building), Read))),
        (json!({"indexSync":{"state":"building"},"pendingChanges":{"added":1,"modified":0,"removed":0}}), vec!["pendingChanges"], Some((NotYet(Building), UnknownState))),
        (json!({"indexSync":{"state":"building"},"pendingChanges":{"added":1,"modified":0,"removed":0}}), vec!["state"], Some((Stale("pending changes: 1 added, 0 modified, 0 removed".into()), Read))),
        (json!({"indexSync":{"state":"running"},"pendingChanges":{"added":1,"modified":0,"removed":0}}), vec![], Some((NotYet(Building), Read))),
        (json!({"indexSync":{"state":"building"},"indexJob":"rebuildingOrRemoving","pendingChanges":{"added":1,"modified":0,"removed":0}}), vec![], Some((NotYet(Building), Read))),
    ] {
        let actual = status_keys(&status, &status.to_string(), &late);
        if actual != expected {
            failures.push(format!("{status}, late {late:?}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
