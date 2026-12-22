use crate::{grep_cut::GrepCut, CliTing};
use cjin_ting::{Declaration, TingError};
use std::collections::BTreeMap;
use std::time::Instant;

impl CliTing {
    pub(crate) fn split_capped(
        &self,
        pattern: &str,
        under: &str,
        words: Option<&[String]>,
        until: Option<Instant>,
        out: &mut BTreeMap<String, Vec<Declaration>>,
        cut: &mut GrepCut,
    ) -> Result<(), TingError> {
        for (name, declaration) in self.split_grep(pattern, under, words, until, cut)? {
            if let Some(list) = out.get_mut(&name) {
                list.push(declaration);
            }
        }
        Ok(())
    }
}
