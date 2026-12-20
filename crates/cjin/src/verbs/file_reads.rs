use super::not_known::NotKnown;

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct FileReads {
    pub(super) stored: Vec<(String, String, String)>,
    pub(super) not_known: Vec<NotKnown>,
}
