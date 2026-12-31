use crate::World;
use cjin_cases::{TestCase, TestKind};
use std::cell::RefCell;
use std::collections::BTreeMap;

pub(crate) struct BuildsFromOnce<'a> {
    world: &'a World<'a>,
    asked: RefCell<BTreeMap<(String, String, String), Option<bool>>>,
}

impl<'a> BuildsFromOnce<'a> {
    pub(crate) fn new(world: &'a World<'a>) -> Self {
        Self { world, asked: RefCell::new(BTreeMap::new()) }
    }

    pub(crate) fn ask(&self, case: &TestCase, file: &str) -> Option<bool> {
        let key = (case.runner.clone(), target(case), file.to_owned());
        if let Some(answer) = self.asked.borrow().get(&key) {
            return *answer;
        }
        let kind = self.world.config.runner(&case.runner).map_or("", |r| r.kind.as_str());
        let answer = self.world.runners.runner(kind).builds_from(case, file);
        self.asked.borrow_mut().insert(key, answer);
        answer
    }
}

fn target(case: &TestCase) -> String {
    match &case.kind {
        TestKind::Cargo { root, kind, target, .. } => format!("{root}/{kind}/{target}"),
        _ => case.file(),
    }
}

#[cfg(test)]
#[path = "builds_from_once_tests.rs"]
mod tests;
