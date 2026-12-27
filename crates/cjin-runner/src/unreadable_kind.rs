use read_regular::PathKind;

pub(crate) fn unreadable_kind(kind: PathKind) -> bool {
    matches!(kind, PathKind::Special | PathKind::Regular { readable: false } | PathKind::Unreadable)
}
