use crate::cases::FileKind;
use cjin_nodes::Tree;

pub(crate) fn unplaced_left_out(tree: &Tree, zone_asked: bool, kind: FileKind, file: &str) -> bool {
    crate::undeclared_gate_open::undeclared_gate_open(tree, zone_asked)
        && kind == FileKind::Untold
        && cjin_nodes::zone_of(tree, file).is_none()
}
