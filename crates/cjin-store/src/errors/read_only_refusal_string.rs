use super::ReadOnlyRefusal;

impl From<ReadOnlyRefusal> for String {
    fn from(error: ReadOnlyRefusal) -> String {
        error.to_string()
    }
}
