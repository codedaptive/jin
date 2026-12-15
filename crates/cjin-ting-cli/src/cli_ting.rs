use crate::{parse_reach, parse_tests};
use cjin_ting::{Passage, Reach, TestFile, Ting, TingError};
use std::path::PathBuf;

/// A Ting executable and the repository it answers for.
pub struct CliTing {
    pub(crate) program: PathBuf,
    pub(crate) top: PathBuf,
}

impl Ting for CliTing {
    fn test_files(&self) -> Result<Vec<TestFile>, TingError> {
        let output = self.run(&["--version"], None)?;
        let version = output.split_whitespace().next().unwrap_or_default();
        let number = version.split('.').map(str::parse::<u32>).collect::<Result<Vec<_>, _>>().ok().filter(|n| n.len() == 3);
        let Some(number) = number else {
            return Err(TingError::Other(format!("cannot read a version from ccting --version: {:?}", output.trim())));
        };
        if number < vec![1, 0, 1] {
            return Err(TingError::TooOld(version.into()));
        }
        parse_tests(&self.run(&["tests", "--json", "-p"], None)?)
    }

    fn reach(&self, changed: &[String]) -> Result<Reach, TingError> {
        if changed.is_empty() {
            return Ok(Reach::default());
        }
        parse_reach(&self.run(&["affected", "--json", "--depth", "2147483647", "-p"], Some(changed))?)
    }

    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> {
        Ok(Passage::CannotSay)
    }
}
