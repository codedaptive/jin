use crate::{parse_reach, parse_tests, path_globs};
use cjin_ting::{Declaration, Passage, Reach, TestFile, Ting, TingError};
use std::path::PathBuf;

pub struct CliTing {
    pub(crate) program: PathBuf,
    pub(crate) top: PathBuf,
    pub(crate) deadline: Option<std::time::Instant>,
    pub(crate) window: std::sync::OnceLock<std::time::Instant>,
    pub(crate) catch_up: std::time::Duration,
}

impl Ting for CliTing {
    /// Ting's answer to `checkpoint`, waiting for it to catch up when it is behind (ruling 92, `catch_up`).
    fn check_fresh(&self) -> Result<(), TingError> {
        self.catch_up()
    }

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

    /// `ccting grep` for the lines declaring any of `names` (`fn` or `func`, then the name), many names to a question
    /// and a question split again when Ting says its answer was cut short; each hit is placed by its file and by the
    /// symbol it opens (`Owner.name` becomes `Owner::name`).
    fn declared_all(&self, names: &[String], under: &str) -> Result<std::collections::BTreeMap<String, Vec<Declaration>>, TingError> {
        self.grep_names(names, under, r"\b(fn|func)\s+", true)
    }

    /// `ccting grep` for the files under `under` in which each of `names` is written as a whole word.
    fn mentioned_all(&self, names: &[String], under: &str) -> Result<std::collections::BTreeMap<String, Vec<String>>, TingError> {
        let found = self.grep_names(names, under, r"\b", false)?;
        Ok(found.into_iter().map(|(name, at)| (name, at.into_iter().map(|d| d.path).collect())).collect())
    }

    /// `ccting affected --depth 1` from `files`, counting as found only the files under `among` (globs from the
    /// project's root, as few calls as keep each glob under `GLOB_BYTES`): a found file ends the walk, and depth 1 keeps
    /// to direct users. Ting's note that depth 1 cut the walk short is that choice, not a gap, and is dropped.
    fn dependents(&self, files: &[String], among: &[String]) -> Result<Reach, TingError> {
        if files.is_empty() || among.is_empty() {
            return Ok(Reach::default());
        }
        let mut reach = Reach::default();
        for glob in path_globs(among) {
            let found = parse_reach(&self.run(&["affected", "--json", "--depth", "1", "--filter", &glob, "-p"], Some(files))?)?;
            reach.tests.extend(found.tests);
            reach.uncertain.extend(found.uncertain);
            reach.notes.extend(found.notes.into_iter().filter(|note| !(note.kind == "cut-short" && note.detail.contains("depth"))));
            reach.stale.extend(found.stale);
        }
        reach.stale.sort();
        reach.stale.dedup();
        reach.complete = reach.notes.is_empty();
        Ok(reach)
    }
}
