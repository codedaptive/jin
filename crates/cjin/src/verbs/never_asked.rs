use cjin_ting::{Passage, Reach, TestFile, Ting, TingError};

pub(crate) struct NeverAsked;

impl Ting for NeverAsked {
    fn test_files(&self) -> Result<Vec<TestFile>, TingError> {
        Err(TingError::Other("proven asks Ting nothing".into()))
    }

    fn reach(&self, _: &[String]) -> Result<Reach, TingError> {
        Err(TingError::Other("proven asks Ting nothing".into()))
    }

    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> {
        Err(TingError::Other("proven asks Ting nothing".into()))
    }
}
