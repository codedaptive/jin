use crate::{HeldTest, Receipt};
use std::collections::BTreeMap;

impl Receipt {
    /// The receipt of a node at a level, standing for only the tests it holds (not `complete`), or Err naming what did
    /// not pass: every held test and every child (its id and outcome) must be a pass, since an error, a dispute or a
    /// blocked child writes no receipt.
    pub fn new(
        node: String,
        level: String,
        code: String,
        files: BTreeMap<String, String>,
        outside: BTreeMap<String, String>,
        tests: Vec<HeldTest>,
        children: Vec<(String, String)>,
    ) -> Result<Self, String> {
        if let Some(test) = tests.iter().find(|test| test.outcome != "pass") {
            return Err(format!("{} is {} (result {}); a receipt is only ever a pass.", test.test, test.outcome, test.result));
        }
        if let Some((id, outcome)) = children.iter().find(|(_, outcome)| outcome != "pass") {
            return Err(format!("the receipt below, {id}, is {outcome}; a receipt is only ever a pass."));
        }
        let children = children.into_iter().map(|(id, _)| id).collect();
        Ok(Self { node, level, code, files, outside, tests, children, complete: false })
    }

    /// The files whose state differs between this receipt and `now` (path to state): edited, new or gone.
    pub fn changed(&self, now: &BTreeMap<String, String>) -> Vec<String> {
        let edited = now.iter().filter(|(path, state)| self.files.get(*path) != Some(state)).map(|(path, _)| path.clone());
        let gone = self.files.keys().filter(|path| !now.contains_key(*path)).cloned();
        let mut changed: Vec<String> = edited.chain(gone).collect();
        changed.sort();
        changed
    }
}
