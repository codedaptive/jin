use cjin_nodes::{Tree, ROOT};

pub(crate) fn undeclared_levels(tree: &Tree, zone: Option<&str>) -> Vec<(String, String)> {
    let top = tree.root().tier;
    let mut places = Vec::new();
    if let Some(id) = zone {
        if let Some(level) = tree.levels().iter().find(|l| tree.tier_of(l).is_some_and(|tier| tier < top)) {
            places.push((id.to_string(), level.clone()));
        }
    }
    if let Some(level) = tree.levels().iter().find(|l| tree.tier_of(l) == Some(top)) {
        places.push((ROOT.to_string(), level.clone()));
    }
    places
}
