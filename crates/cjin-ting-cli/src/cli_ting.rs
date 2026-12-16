use crate::{parse_reach, parse_tests};
use cjin_ting::{Declaration, Passage, Reach, TestFile, Ting, TingError};
use std::path::PathBuf;

/// A Ting executable, the repository it answers for, and the invocation's deadline, past which no call runs.
pub struct CliTing {
    pub(crate) program: PathBuf,
    pub(crate) top: PathBuf,
    pub(crate) deadline: Option<std::time::Instant>,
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

    /// `ccting query <name> --json`, keeping the functions and methods named exactly `name`.
    fn declared(&self, name: &str) -> Result<Vec<Declaration>, TingError> {
        crate::parse_query::parse_query(&self.run(&["query", name, "--json", "--limit", "500", "-p"], None)?, name)
    }

    /// `ccting affected --depth 1` from `files`, counting as found only the files under `among` (one glob from the
    /// project's root): a found file ends the walk, and depth 1 keeps to direct users. Ting's note that depth 1 cut the
    /// walk short is that choice, not a gap, and is dropped.
    fn dependents(&self, files: &[String], among: &[String]) -> Result<Reach, TingError> {
        if files.is_empty() || among.is_empty() {
            return Ok(Reach::default());
        }
        let glob = format!("/{{{}}}", among.iter().flat_map(|p| [p.clone(), format!("{p}/**")]).collect::<Vec<_>>().join(","));
        let mut reach = parse_reach(&self.run(&["affected", "--json", "--depth", "1", "--filter", &glob, "-p"], Some(files))?)?;
        reach.notes.retain(|note| !(note.kind == "cut-short" && note.detail.contains("depth")));
        reach.complete = reach.notes.is_empty();
        Ok(reach)
    }
}
