use crate::{grep_cut::GrepCut, grep_query::GrepQuery, CliTing};
use cjin_ting::{Declaration, TingError};
use std::collections::BTreeMap;

impl CliTing {
    pub(crate) fn split_capped(
        &self,
        query: &GrepQuery<'_>,
        name: &str,
        pattern: &str,
        words: Option<&[String]>,
        out: &mut BTreeMap<String, Vec<Declaration>>,
        cut: &mut GrepCut,
    ) -> Result<(), TingError> {
        for (found, declaration) in self.split_grep(name, pattern, query.under, words, query.until, cut)? {
            if let Some(list) = out.get_mut(&found) {
                list.push(declaration);
            }
        }
        Ok(())
    }
}
