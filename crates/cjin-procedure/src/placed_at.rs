use crate::places::places;
use crate::Declared;
use cjin_nodes::Tree;

pub(crate) fn placed_at(tree: &Tree, file: &str, declared: &Declared, (node, level): (&str, &str)) -> bool {
    places(tree, file, declared).iter().any(|(n, w)| n == node && w == level)
}

#[cfg(test)]
#[path = "placed_at_tests.rs"]
mod placed_at_tests;
