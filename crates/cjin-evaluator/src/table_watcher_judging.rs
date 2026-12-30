use super::{JudgeInputs, TableWatcher};
use cjin_rows::GitView;
use std::collections::BTreeSet;
use std::path::Path;

impl<'a> TableWatcher<'a> {
    pub fn judging(
        mut self, top: &Path, git: &'a dyn GitView, tracked: &'a BTreeSet<String>, aliases: Option<crate::WatchAliases>,
    ) -> Self {
        self.inputs = Some(JudgeInputs { top: plain_path::plain(top), git, tracked, aliases: aliases.unwrap_or_default() });
        self
    }
}
