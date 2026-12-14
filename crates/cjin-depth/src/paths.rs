//! Collapse mutually reachable modules before measuring depth.
use std::collections::{HashMap, HashSet};

type Graph<'a> = HashMap<&'a str, Vec<&'a str>>;

/// Visit only the start's descendants, finishing each module after its children.
fn finish_order<'a>(start: &'a str, graph: &Graph<'a>) -> Vec<&'a str> {
    let mut order = Vec::new();
    let mut seen = HashSet::new();
    let mut stack = vec![(start, false)];
    while let Some((node, finished)) = stack.pop() {
        if finished {
            order.push(node);
        } else if seen.insert(node) {
            stack.push((node, true));
            if let Some(children) = graph.get(node) {
                // The second pass reverses finish order. Prefer the first listed edge on ties.
                stack.extend(children.iter().map(|child| (*child, false)));
            }
        }
    }
    order
}

/// Kosaraju's second pass yields components in dependency order, starting with the test.
fn components<'a>(order: &[&'a str], graph: &Graph<'a>) -> (Vec<Vec<&'a str>>, HashMap<&'a str, usize>) {
    let mut reverse = Graph::new();
    for &node in order {
        for &child in graph.get(node).into_iter().flatten() {
            reverse.entry(child).or_default().push(node);
        }
    }
    let mut groups = Vec::new();
    let mut index = HashMap::new();
    for &root in order.iter().rev() {
        if index.contains_key(root) {
            continue;
        }
        let mut members = Vec::new();
        let mut stack = vec![root];
        while let Some(node) = stack.pop() {
            if let std::collections::hash_map::Entry::Vacant(slot) = index.entry(node) {
                slot.insert(groups.len());
                members.push(node);
                stack.extend(reverse.get(node).into_iter().flatten().copied());
            }
        }
        groups.push(members);
    }
    (groups, index)
}

/// Each link crosses between components and retains both ends of the actual import.
#[derive(Default)]
pub(super) struct Path<'a> {
    pub reachable: usize,
    pub links: Vec<(&'a str, &'a str)>,
    /// Cycles along this path, keyed by the module where the path enters them.
    pub cycles: HashMap<&'a str, Vec<&'a str>>,
}

/// Count distinct reachable files and follow the longest path up to the requested number of links.
pub(super) fn longest<'a>(
    start: &'a str,
    edges: impl IntoIterator<Item = (&'a str, &'a str)>,
    cap: usize,
) -> Path<'a> {
    let mut graph = Graph::new();
    for (from, to) in edges {
        graph.entry(from).or_default().push(to);
    }
    let (mut groups, index) = components(&finish_order(start, &graph), &graph);
    let mut depth = vec![0; groups.len()];
    let mut previous = vec![None; groups.len()];
    let mut best = 0;
    'search: for (i, members) in groups.iter().enumerate() {
        for &node in members {
            for &target in graph.get(node).into_iter().flatten() {
                let j = index[target];
                if i != j && depth[j] <= depth[i] {
                    depth[j] = depth[i] + 1;
                    previous[j] = Some((i, node, target));
                    if depth[j] > depth[best] {
                        best = j;
                        if depth[best] >= cap {
                            break 'search;
                        }
                    }
                }
            }
        }
    }
    let mut path = Path { reachable: index.len(), ..Default::default() };
    loop {
        let entry = previous[best].map_or(start, |(_, _, to)| to);
        if groups[best].len() > 1 {
            path.cycles.insert(entry, std::mem::take(&mut groups[best]));
        }
        let Some((parent, from, to)) = previous[best] else { break };
        path.links.push((from, to));
        best = parent;
    }
    path.links.reverse();
    path
}
