// codechi:test zut
use crate::status_keys::status_keys;
use cjin_ting::{NotReady::{Failed, Incomplete, NotYet}, NotYetWhy::{Building, Queued}};
use serde_json::json;

#[test]
fn status_keys_in_priority_order() {
    let mut failures = Vec::new();
    for (status, expected) in [
        (json!({"layerBuild":{"state":"queued","queuePlace":7}}), Some(NotYet(Queued(7)))),
        (json!({"layerBuild":{"state":"queued"}}), Some(NotYet(Building))),
        (json!({"layerBuild":{"state":"running"}}), Some(NotYet(Building))),
        (json!({"layerBuild":{"state":"failed","message":"busy"},"indexSync":{"state":"running"}}),
            Some(Failed("layer build failed: busy".into()))),
        (json!({"layerBuild":{"state":"failed","error":"busy"}}), Some(Failed("layer build failed".into()))),
        (json!({"layerBuild":{"state":"failed","message":"busy"}}), Some(Failed("layer build failed: busy".into()))),
        (json!({"layerBuild":{"state":"built"}}), None),
        (json!({"layerBuild":{"state":"building"}}), Some(NotYet(Building))),
        (json!({"layerBuild":{}}), Some(NotYet(Building))),
        (json!({"layerBuild":{"state":5}}), Some(NotYet(Building))),
        (json!({"layerBuild":{"state":"partial"}}), Some(Incomplete("layer build partial".into()))),
        (json!({"layerBuild":{"state":"partial","message":"x"}}), Some(Incomplete("layer build partial: x".into()))),
        (json!({"layerBuild":{"state":"partial"},"indexSync":{"state":"queued","queuePlace":2}}), Some(NotYet(Queued(2)))),
        (json!({"layerBuild":{"state":"partial"},"indexSync":{"state":"running"}}), Some(NotYet(Building))),
        (json!({"layerBuild":{"state":"partial"},"indexJob":"rebuildingOrRemoving"}), Some(NotYet(Building))),
        (json!({"layerBuild":{"state":"partial"},"rebuildInProgress":true}), Some(NotYet(Building))),
        (json!({"layerBuild":{"state":"partial"},"index":{"state":"indexing"}}), Some(NotYet(Building))),
        (json!({"layerBuild":{"state":"partial"},"rebuildInProgress":false,"index":{"state":"complete"}}), Some(Incomplete("layer build partial".into()))),
        (json!({"indexSync":{"state":"queued","queuePlace":3},"indexJob":"rebuildingOrRemoving"}), Some(NotYet(Queued(3)))),
        (json!({"indexSync":{"state":"queued"}}), Some(NotYet(Building))),
        (json!({"indexSync":{"state":"running"}}), Some(NotYet(Building))),
        (json!({"indexJob":"rebuildingOrRemoving"}), Some(NotYet(Building))),
        (json!({}), None),
    ] {
        let actual = status_keys(&status);
        if actual != expected {
            failures.push(format!("{status}: expected {expected:?}, got {actual:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
