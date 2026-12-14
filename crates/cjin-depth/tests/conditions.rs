use cjin_cases::FeedbackConfig;
use cjin_depth::deep_feedback;
use serde_json::{json, Value};
use std::collections::BTreeMap;
use std::sync::Arc;

fn graph() -> BTreeMap<String, Arc<Value>> {
    let packages: Vec<_> = ["a", "b", "c", "d", "e"]
        .map(
            |name| json!({"id":name,"name":name,"targets":[{"kind":["lib"]}],"manifest_path":format!("/repo/{name}/Cargo.toml")}),
        )
        .into();
    let nodes: Vec<_> = [("a", "b", Some("dev")), ("b", "c", None), ("c", "d", None), ("d", "e", None), ("e", "a", Some("dev"))]
        .map(|(id, dep, kind)| json!({"id":id,"deps":[{"pkg":dep,"dep_kinds":[{"kind":kind}]}]}))
        .into();
    [("a".into(), Arc::new(json!({"packages":packages,"resolve":{"nodes":nodes}})))].into()
}
#[test]
fn integration_test_using_its_own_library_starts_at_that_library() {
    let mut meta = graph();
    let value = Arc::make_mut(meta.get_mut("a").unwrap());
    value["packages"][0]["targets"] = json!([{"kind":["lib"]},{"kind":["test"],"name":"integration"}]);
    value["resolve"]["nodes"][0]["deps"] = json!([
        {"pkg":"a","dep_kinds":[{"kind":"dev"}]},
        {"pkg":"b","dep_kinds":[{"kind":null}]}
    ]);
    let tests = [("rs:a/test/integration::uses_library", "a")];
    let mut config = FeedbackConfig { max_depth: 4, ..Default::default() };
    assert!(deep_feedback("/repo".as_ref(), &meta, &tests, &config).is_empty());
    config.max_depth = 3;
    let found = deep_feedback("/repo".as_ref(), &meta, &tests, &config);
    assert!(found[0].nature.ends_with("compile 5 local crates; the longest path has 4 links: a → b → c → d → e."));
    assert!(found[0].recommendation.as_ref().unwrap().starts_with("make a depend on an interface of b "));
}

#[test]
fn longest_path_follows_dev_only_at_root() {
    let config = FeedbackConfig { interfaces: vec!["b*".into()], ..Default::default() };
    let found = deep_feedback("/repo".as_ref(), &graph(), &[("one", "a"), ("two", "a")], &config);
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].tests, ["one", "two"]);
    assert!(found[0].nature.contains("4 links: a → b → c → d → e"));
    assert!(found[0].recommendation.as_ref().unwrap().contains("make b depend"));
}
#[test]
fn skips_programs_missing_metadata_and_depth_at_limit() {
    let mut config = FeedbackConfig { max_depth: 4, ..Default::default() };
    let check = |cfg: &FeedbackConfig| deep_feedback("/repo".as_ref(), &graph(), &[("t", "a"), ("x", "missing")], cfg);
    assert!(check(&config).is_empty());
    config.max_depth = 3;
    config.recommendations = false;
    assert!(check(&config)[0].recommendation.is_none());
    config.programs.push("a".into());
    assert!(check(&config).is_empty());
}

#[test]
fn build_edges_macros_and_external_sources_do_not_count() {
    for edge in ["build", "macro", "registry"] {
        let mut meta = graph();
        let value = Arc::make_mut(meta.get_mut("a").unwrap());
        match edge {
            "build" => value["resolve"]["nodes"][1]["deps"][0]["dep_kinds"][0]["kind"] = json!("build"),
            "macro" => value["packages"][2]["targets"][0]["kind"] = json!(["proc-macro"]),
            _ => value["packages"][2]["source"] = json!("registry"),
        }
        let config = FeedbackConfig { max_depth: 1, ..Default::default() };
        assert!(deep_feedback("/repo".as_ref(), &meta, &[("t", "a")], &config).is_empty());
    }
}
