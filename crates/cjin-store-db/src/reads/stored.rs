pub(super) enum Stored<T> {
    Absent,
    Damaged,
    Readable(T),
}
