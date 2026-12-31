use read_regular::PathShape;

pub(super) fn absent_changed(state: PathShape, made: impl FnOnce() -> bool) -> bool {
    match state {
        PathShape::Absent => false,
        PathShape::Regular | PathShape::Directory => !made(),
        PathShape::Special | PathShape::Unreadable => true,
    }
}

#[cfg(test)]
#[path = "absent_changed_tests.rs"]
mod tests;
