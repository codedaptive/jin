use crate::{parse_query::parse_query, parse_reach, path_globs, too_old::too_old};
use cjin_ting::{Declaration, NotReady, Passage, Reach, TestFile, TestListing, Ting, TingError};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::{Duration, Instant};

const QUERY_LIMIT: usize = 500;

pub struct CliTing {
    pub(crate) program: PathBuf,
    pub(crate) top: PathBuf,
    pub(crate) deadline: Option<Instant>,
    pub(crate) watchers: std::sync::Mutex<Vec<std::thread::JoinHandle<()>>>,
    pub(crate) window: std::sync::OnceLock<Instant>,
    pub(crate) synced: std::sync::atomic::AtomicBool,
    pub(crate) indexed: std::sync::atomic::AtomicBool,
    pub(crate) idle: std::sync::Mutex<crate::idle_clock::IdleClock>,
    pub(crate) catch_up: Duration,
    pub(crate) idle_floor: Duration,
    pub(crate) ready_bound: Duration,
    pub(crate) question_bound: Duration,
    pub(crate) call_end: std::sync::Arc<std::sync::Mutex<Option<Instant>>>,
}

impl Ting for CliTing {
    fn ready(&self) -> Result<(), NotReady> {
        self.status(None)
    }

    fn await_ready(&self, until: Instant, left_out: &BTreeSet<String>) -> Result<(), NotReady> {
        self.lower_call_end(until);
        self.wait_ready(until, left_out)
    }

    fn check_fresh(&self, until: Instant, left_out: &BTreeSet<String>) -> Result<(), TingError> {
        self.lower_call_end(until);
        self.catch_up(Some(until), left_out, true).map_err(TingError::from)
    }

    fn test_files(&self, left_out: &BTreeSet<String>) -> Result<Vec<TestFile>, TingError> {
        let (listing, held) = self.test_listing_and_reason(left_out)?;
        held.map_or(Ok(listing.files), |reason| Err(TingError::NotReady(reason)))
    }

    fn test_listing(&self, left_out: &BTreeSet<String>) -> Result<TestListing, TingError> {
        self.test_listing_and_reason(left_out).map(|(listing, _)| listing)
    }

    fn reach(&self, changed: &[String]) -> Result<Reach, TingError> {
        self.later(None, |until| {
            if changed.is_empty() {
                return Ok(Reach::default());
            }
            parse_reach(&self.run(&["affected", "--json", "--depth", "2147483647", "-p"], Some(changed), until)?)
        })
    }

    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> {
        Ok(Passage::CannotSay)
    }

    fn declared(&self, name: &str) -> Result<Result<Vec<Declaration>, NotReady>, TingError> {
        self.later(None, |until| {
            parse_query(&self.run(&["query", name, "--json", "--limit", &QUERY_LIMIT.to_string(), "-p"], None, until)?, name, QUERY_LIMIT)
        })
    }

    fn declared_all(&self, names: &[String], under: &str, end: Instant)
        -> Result<BTreeMap<String, Result<Vec<Declaration>, NotReady>>, TingError> {
        self.later(Some(end), |until| self.grep_names(names, under, r"\b(fn|func)\s+", true, until))
    }

    fn mentioned_all(&self, names: &[String], under: &str, end: Instant)
        -> Result<BTreeMap<String, Result<Vec<String>, NotReady>>, TingError> {
        self.later(Some(end), |until| {
            let found = self.grep_names(names, under, r"\b", false, until)?;
            Ok(found.into_iter().map(|(name, at)| (name, at.map(|at| at.into_iter().map(|d| d.path).collect()))).collect())
        })
    }

    fn dependents(&self, files: &[String], among: &[String]) -> Result<Reach, TingError> {
        self.later(None, |until| {
            if files.is_empty() || among.is_empty() {
                return Ok(Reach::default());
            }
            let mut reach = Reach::default();
            for glob in path_globs(among) {
                let args = ["affected", "--json", "--depth", "1", "--filter", &glob, "-p"];
                let found = parse_reach(&self.run(&args, Some(files), until)?)?;
                reach.tests.extend(found.tests);
                reach.uncertain.extend(found.uncertain);
                reach.notes.extend(found.notes.into_iter().filter(|note| !(note.kind == "cut-short" && note.detail.contains("depth"))));
                reach.stale.extend(found.stale);
            }
            reach.stale.sort();
            reach.stale.dedup();
            reach.complete = reach.notes.is_empty();
            Ok(reach)
        })
    }
}

impl CliTing {
    fn test_listing_and_reason(&self, left_out: &BTreeSet<String>) -> Result<(TestListing, Option<NotReady>), TingError> {
        self.later(None, |until| {
            let output = self.run(&["--version"], None, until)?;
            match too_old(&output) {
                None => Err(TingError::Other(format!("cannot read a version from ccting --version: {:?}", output.trim()))),
                Some(true) => Err(TingError::TooOld(output.split_whitespace().next().unwrap_or_default().into())),
                Some(false) => self.list_tests(until, left_out),
            }
        })
    }
}
