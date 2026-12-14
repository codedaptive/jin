use cjin_cases::FeedbackConfig;
use cjin_depth::python::findings;

fn chain(names: &[&str]) -> Vec<(String, String)> {
    names.windows(2).map(|p| (p[0].into(), p[1].into())).collect()
}

#[test]
fn a_large_clique_counts_as_one_module_between_the_test_and_a_leaf() {
    let mut edges = chain(&["t", "0"]);
    for a in 0..100 {
        for b in 0..100 {
            if a != b {
                edges.push((a.to_string(), b.to_string()));
            }
        }
    }
    edges.push(("99".into(), "leaf".into()));
    let config = FeedbackConfig { max_depth: 1, ..Default::default() };
    let found = findings([("id", "t".into(), edges.as_slice())], &config);
    assert!(found[0].nature.contains("2 links: t → 0 (cycle: "), "{}", found[0].nature);
    assert!(found[0].nature.ends_with(" via 99 → leaf."));
}

#[test]
fn cap_starts_eleven_links_above_the_limit() {
    let edges: Vec<_> = (0..1000).map(|i| (i.to_string(), (i + 1).to_string())).collect();
    let check = |n| findings([("id", "0".into(), &edges[..n])], &FeedbackConfig::default());
    assert!(check(13)[0].nature.contains("has 13 links"));
    let capped = check(1000);
    assert!(capped[0].nature.contains("at least 14 links"));
    assert!(capped[0].nature.ends_with(" → 14."));
}

#[test]
fn an_interface_glob_skips_the_first_link_on_the_longest_path() {
    let mut edges = chain(&["t", "lib/a", "b", "c", "d"]);
    edges.extend(chain(&["t", "c"]));
    let config = FeedbackConfig { interfaces: vec!["lib/*".into()], ..Default::default() };
    let found = findings([("id", "t".into(), edges.as_slice())], &config);
    assert!(found[0].nature.contains("4 links: t → lib/a → b → c → d"));
    assert!(found[0].recommendation.as_ref().unwrap().contains("give lib/a an interface for b"));
}

#[test]
fn a_program_path_is_exempt() {
    let config = FeedbackConfig { programs: vec!["tests/*".into()], ..Default::default() };
    let edges = chain(&["tests/t", "a", "b", "c", "d"]);
    assert!(findings([("id", "tests/t".into(), edges.as_slice())], &config).is_empty());
}

#[test]
fn one_finding_names_the_deep_runs_in_the_file() {
    let short = chain(&["t", "a", "b", "c"]);
    let long = chain(&["t", "a", "b", "c", "d"]);
    let longer = chain(&["t", "x", "y", "z", "p", "q"]);
    let tests = [("one", &long), ("two", &longer), ("three", &short)];
    let found = findings(tests.map(|(id, edges)| (id, "t".into(), edges.as_slice())), &Default::default());
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].tests, ["one", "two"]);
    assert!(found[0].nature.contains("5 links: t → x → y → z → p → q"));
}

#[test]
fn paths_never_join_edges_from_different_runs() {
    let a = chain(&["t", "a", "b", "c"]);
    let b = chain(&["t", "c", "d"]);
    let tests = [("one", "t".into(), a.as_slice()), ("two", "t".into(), b.as_slice())];
    assert!(findings(tests, &Default::default()).is_empty());
}

#[test]
fn recommendations_can_be_disabled() {
    let config = FeedbackConfig { recommendations: false, ..Default::default() };
    let edges = chain(&["t", "a", "b", "c", "d"]);
    assert!(findings([("id", "t".into(), edges.as_slice())], &config)[0].recommendation.is_none());
}

#[test]
fn the_advice_uses_the_importer_that_leaves_the_cycle() {
    let mut imports = chain(&["t", "api", "worker", "api"]);
    imports.extend(chain(&["worker", "leaf"]));
    let config = FeedbackConfig { max_depth: 1, interfaces: vec!["api".into()], ..Default::default() };
    let found = findings([("id", "t".into(), imports.as_slice())], &config);
    assert!(found[0].recommendation.as_ref().unwrap().contains("give worker an interface for leaf"));
}

#[test]
fn the_path_names_all_members_even_when_the_test_is_in_a_cycle() {
    let mut edges = chain(&["t", "middle", "exit", "t"]);
    edges.extend(chain(&["exit", "leaf"]));
    let config = FeedbackConfig { max_depth: 0, ..Default::default() };
    let found = findings([("id", "t".into(), edges.as_slice())], &config);
    let nature = &found[0].nature;
    assert!(nature.contains("t (cycle: ") && nature.contains("middle") && nature.ends_with(" via exit → leaf."));
}

#[test]
fn distinct_modules_include_cycle_members_but_exclude_the_test_and_unreachable_files() {
    let mut edges = chain(&["t", "a", "b", "a"]);
    edges.extend(chain(&["b", "leaf"]));
    edges.extend(chain(&["other", "leaf"]));
    let config = FeedbackConfig { max_depth: 1, ..Default::default() };
    let found = findings([("id", "t".into(), edges.as_slice())], &config);
    assert!(found[0].nature.contains("reaches 3 local modules"), "{}", found[0].nature);
}

#[test]
fn a_disconnected_chain_cannot_make_the_test_deep() {
    let mut edges = chain(&["t", "a"]);
    edges.extend(chain(&["other", "b", "c", "d", "e"]));
    assert!(findings([("id", "t".into(), edges.as_slice())], &Default::default()).is_empty());
}
