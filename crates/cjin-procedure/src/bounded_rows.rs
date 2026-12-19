use cjin_rows::RowSource;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicBool, AtomicU64};
use std::sync::Mutex;
use std::time::Duration;

pub(crate) const CHECK_BUDGET: Duration = Duration::from_secs(60);
pub(crate) const UNCHECKED: &str = "unchecked";

type PathKey = (String, String);
type AnswerKey = (PathKey, Option<String>);

pub(crate) struct BoundedRows<'a> {
    pub(super) rows: &'a (dyn RowSource + Sync),
    pub(super) clock: &'a (dyn Fn() -> Duration + Sync),
    pub(super) budget: Duration,
    pub(super) spent: AtomicU64,
    pub(super) armed: AtomicBool,
    pub(super) memo: Mutex<HashMap<AnswerKey, String>>,
    pub(super) missed: Mutex<HashSet<PathKey>>,
    pub(super) position: Mutex<(String, String)>,
    pub(super) fired: Mutex<Option<(String, String, f64)>>,
}

impl<'a> BoundedRows<'a> {
    pub(crate) fn new(
        rows: &'a (dyn RowSource + Sync),
        clock: &'a (dyn Fn() -> Duration + Sync),
        budget: Duration,
    ) -> Self {
        Self {
            rows,
            clock,
            budget,
            spent: AtomicU64::new(0),
            armed: AtomicBool::new(true),
            memo: Mutex::default(),
            missed: Mutex::default(),
            position: Mutex::default(),
            fired: Mutex::default(),
        }
    }
}
