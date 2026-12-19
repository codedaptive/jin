use crate::{undeclared_levels, Tree, ROOT};

pub fn effective_levels(tree: &Tree, level: Option<&str>, zone: Option<&str>) -> Vec<(String, String)> {
    match (level, level.and_then(|word| tree.tier_of(word)), zone) {
        (Some(word), Some(tier), _) if tier == tree.root().tier => vec![(ROOT.to_string(), word.to_string())],
        (Some(word), Some(_), Some(id)) => vec![(id.to_string(), word.to_string())],
        _ => undeclared_levels(tree, zone),
    }
}
