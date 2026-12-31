use crate::scope::Scope;
use std::collections::BTreeSet;

pub(crate) fn outside_reads(scope: &Scope, level: &str, test: &str, paths: &BTreeSet<String>) -> Option<String> {
    let zoned: Vec<(&String, String)> = paths.iter()
        .filter_map(|p| scope.tree.path_to(p).into_iter().find(|n| n.id.starts_with("zone:")).map(|n| (p, n.id.clone())))
        .collect();
    let (first, zone) = zoned.first()?;
    let more = cjin_cases::and_more(&zoned, 1).map_or_else(String::new, |m| format!(" {m} files outside its zone"));
    Some(format!("{test} is declared {level} but reads {first} in {zone}{more}; those reads never make it stale."))
}
