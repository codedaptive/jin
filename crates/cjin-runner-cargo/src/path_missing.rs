use read_regular::PathKind;

pub(super) fn path_missing(error: &std::io::Error) -> bool {
    PathKind::from(error) == PathKind::Absent
}
