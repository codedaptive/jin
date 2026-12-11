use super::FileChange;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ChangedFiles {
    Named(Vec<FileChange>),
    NotKnown,
}
