use cjin_nodes::Tree;

pub(crate) fn undeclared_gate_open(tree: &Tree, zone_asked: bool) -> bool {
    !zone_asked && cjin_nodes::undeclared_levels(tree, None).is_empty()
}
