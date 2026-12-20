use super::*;
use crate::sources_fixture::Source;
use cjin_rows::{blob_id, Row, WT};
use serde_json::json;

#[test]
fn keeps_only_matching_path_packages() {
    let meta = json!({"packages":[
        {"name":"kit","version":"1.0.0","source":null},
        {"name":"dep","version":"1.0.0","source":"registry"}
    ]});
    let versions = json!({"packages":[
        {"name":"kit","version":"1.0.0","source":null},
        {"name":"kit","version":"2.0.0","source":null}
    ]});
    let records = Sources::from([
        ("kit@1.0.0".into(), vec![Row::new(WT, "one/lib.rs", "current")]),
        ("kit@2.0.0".into(), vec![Row::new(WT, "two/lib.rs", "other")]),
    ]);
    let record = |row| Some(Sources::from([("kit@1.0.0".into(), vec![row])]));
    let stale = (vec![String::from("kit@1.0.0")], vec![]);
    let kept = (vec![], vec![String::from("kit@1.0.0")]);
    for (case, packages, sources, expected) in [
        ("no record", &meta, None, stale.clone()),
        ("matching", &meta, record(Row::new(WT, "lib.rs", "current")), kept.clone()),
        ("changed", &meta, record(Row::new(WT, "lib.rs", "other")), stale.clone()),
        ("absent", &meta, Some(Sources::new()), stale.clone()),
        ("another top", &meta, record(Row::new("folder", "CARGO_MANIFEST_DIR", blob_id(b"/there"))), stale),
        ("same top", &meta, record(Row::new("folder", "CARGO_MANIFEST_DIR", blob_id(b"/here"))), kept),
        ("versions", &versions, Some(records), (vec!["kit@2.0.0".into()], vec!["kit@1.0.0".into()])),
    ] {
        assert_eq!(stale_sources(packages, sources.as_ref(), &Source), expected, "{case}");
    }
}
