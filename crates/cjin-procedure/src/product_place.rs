use cjin_nodes::Tree;

pub(crate) fn product_place(tree: &Tree, file: &str) -> Option<(String, String)> {
    let lowest = tree.levels().first()?;
    let owner = tree.owner(file, lowest).ok()?;
    Some((owner.id.clone(), lowest.clone()))
}
