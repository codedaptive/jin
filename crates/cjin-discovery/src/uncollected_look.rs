use crate::MissingStore;
use cjin_cases::RunnerConfig;
use cjin_rows::Row;

pub(crate) struct UncollectedLook<'a> {
    pub root: &'a str,
    pub runner: &'a RunnerConfig,
    pub configured: &'a RunnerConfig,
    pub source: &'a str,
    pub db: &'a MissingStore<'a>,
    pub current: &'a dyn Fn(&Row) -> String,
    pub picked: &'a dyn Fn(&str) -> bool,
}
