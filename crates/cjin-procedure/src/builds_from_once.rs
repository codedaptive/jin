use crate::Runners;
use cjin_cases::{JinConfig, TestCase};
use std::cell::RefCell;
use std::collections::BTreeMap;

type Answers = BTreeMap<(String, String, String), Option<bool>>;

pub(crate) struct BuildsFromOnce<'a> {
    config: &'a JinConfig,
    runners: &'a dyn Runners,
    asked: RefCell<Answers>,
}

impl<'a> BuildsFromOnce<'a> {
    pub(crate) fn new(config: &'a JinConfig, runners: &'a dyn Runners) -> Self {
        Self { config, runners, asked: RefCell::default() }
    }

    pub(crate) fn ask(&self, case: &TestCase, file: &str) -> Option<bool> {
        let key = (case.runner.clone(), case.target_key(), file.to_owned());
        *self.asked.borrow_mut().entry(key).or_insert_with(|| {
            let runner = self.config.runner(&case.runner)?;
            self.runners.runner(&runner.kind).builds_from(case, file)
        })
    }
}
