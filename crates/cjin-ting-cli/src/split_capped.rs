use crate::CliTing;
use cjin_ting::{Declaration, TingError};
use std::collections::{BTreeMap, BTreeSet};
use std::time::Instant;

impl CliTing {
    pub(crate) fn split_capped(
        &self,
        pattern: &str,
        under: &str,
        words: Option<&[String]>,
        until: Option<Instant>,
        out: &mut BTreeMap<String, Vec<Declaration>>,
        failed: &mut BTreeSet<String>,
        partial: &mut bool,
    ) -> Result<(), TingError> {
        let found = self.split_grep(pattern, under, words, until, failed, partial)?;
        for (name, declaration) in found {
            if let Some(list) = out.get_mut(&name) {
                list.push(declaration);
            }
        }
        Ok(())
    }
}
