use crate::Declared;
use cjin_nodes::{effective_levels, undeclared_levels, zone_of, Tree};

pub(crate) fn places(tree: &Tree, file: &str, declared: &Declared) -> Vec<(String, String)> {
    let zone = zone_of(tree, file);
    match declared {
        Declared::Listed(word) => effective_levels(tree, Some(word), zone.as_deref()).into_iter()
            .filter(|(_, level)| level == word).collect(),
        Declared::Undeclared | Declared::Unlisted(_) => undeclared_levels(tree, zone.as_deref()),
    }
}
