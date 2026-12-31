use cjin_nodes::Tree;

pub(crate) fn file_levels(
    tree: &Tree,
    word: Option<&str>,
    path: &str,
    product: bool,
    lowest: Option<&String>,
) -> Vec<String> {
    if product && word.is_none() {
        return lowest.into_iter().cloned().collect();
    }
    let zone = cjin_nodes::zone_of(tree, path);
    let mut levels: Vec<String> = cjin_nodes::effective_levels(tree, word, zone.as_deref())
        .into_iter().map(|(_, word)| word).collect();
    levels.dedup();
    levels
}
