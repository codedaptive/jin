// codechi:test zut
use crate::status_keys::status_keys;
use cjin_ting::{NotReady::{Failed, NotYet}, NotYetWhy::{Building, Queued}};
use serde_json::json;

#[test]
fn status_keys_in_priority_order() {
    for (status, expected) in [
        (json!({"layerBuild":{"state":"queued","queuePlace":7}}), Some(NotYet(Queued(7)))),
        (json!({"layerBuild":{"state":"queued"}}), Some(NotYet(Building))),
        (json!({"layerBuild":{"state":"running"}}), Some(NotYet(Building))),
        (json!({"layerBuild":{"state":"waiting"}}), Some(NotYet(Building))),
        (json!({"layerBuild":{"state":"failed","error":"busy"},"indexSync":{"state":"running"}}),
            Some(Failed("layer build failed: busy".into()))),
        (json!({"layerBuild":{"state":"failed","message":"busy"}}), Some(Failed("layer build failed: busy".into()))),
        (json!({"layerBuild":{"state":"built"}}), None),
        (json!({"layerBuild":{"state":"building"}}), None),
        (json!({"indexSync":{"state":"queued","queuePlace":3},"indexJob":"rebuildingOrRemoving"}), Some(NotYet(Queued(3)))),
        (json!({"indexSync":{"state":"queued"}}), Some(NotYet(Building))),
        (json!({"indexSync":{"state":"running"}}), Some(NotYet(Building))),
        (json!({"indexJob":"rebuildingOrRemoving"}), Some(NotYet(Building))),
        (json!({}), None),
    ] {
        assert_eq!(status_keys(&status), expected, "{status}");
    }
}
