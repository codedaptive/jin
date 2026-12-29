// codechi:test zut
use crate::{group_kept, NamedBy::{self, Groups, Root}};
use std::collections::HashMap;

type Graph = HashMap<&'static str, NamedBy<&'static str>>;

#[test]
fn group_kept_needs_a_root_above_the_group() {
    let rows: [(&str, Graph, bool); 6] = [
        ("start is a root", HashMap::from([("a", Root)]), true),
        ("chain to a root", HashMap::from([("a", Groups(vec!["b"])), ("b", Groups(vec!["c"])), ("c", Root)]), true),
        ("chain with no root", HashMap::from([("a", Groups(vec!["b"])), ("b", Groups(vec!["c"])), ("c", Groups(vec![]))]), false),
        ("cycle with no root", HashMap::from([("a", Groups(vec!["b"])), ("b", Groups(vec!["a"]))]), false),
        ("names itself", HashMap::from([("a", Groups(vec!["a"]))]), false),
        ("cycle with a root", HashMap::from([("a", Groups(vec!["b"])), ("b", Groups(vec!["a", "r"])), ("r", Root)]), true),
    ];
    let wrong: Vec<_> = rows.into_iter()
        .filter_map(|(name, graph, expected)| {
            let kept = group_kept("a", |node| Ok::<_, String>(graph[node].clone()));
            (kept != Ok(expected)).then(|| format!("{name}: {kept:?}, expected {expected}"))
        })
        .collect();
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn group_kept_asks_each_group_once() {
    let graph: Graph = HashMap::from([
        ("a", Groups(vec!["b", "c"])),
        ("b", Groups(vec!["d"])),
        ("c", Groups(vec!["d"])),
        ("d", Groups(vec!["a"])),
    ]);
    let mut asked = Vec::new();
    let kept = group_kept("a", |node| {
        asked.push(*node);
        Ok::<_, String>(graph[node].clone())
    });
    asked.sort_unstable();
    assert_eq!((kept, asked), (Ok(false), vec!["a", "b", "c", "d"]));
}

#[test]
fn group_kept_returns_the_lookup_error() {
    let kept = group_kept("a", |node| match *node {
        "a" => Ok(Groups(vec!["b"])),
        _ => Err("unreadable"),
    });
    assert_eq!(kept, Err("unreadable"));
}
