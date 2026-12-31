use read_regular::PathKind;

pub(super) fn missing(error: &std::io::Error) -> bool {
    PathKind::from(error) == PathKind::Absent
}
