use crate::places::places;
use crate::Declared;

pub(crate) fn runs_at(tree: &cjin_nodes::Tree, file: &str, declared: &Declared) -> bool {
    matches!(declared, Declared::Listed(_)) && !places(tree, file, declared).is_empty()
}
