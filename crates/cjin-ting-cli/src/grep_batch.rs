use crate::{grep_cut::GrepCut, grep_names::escape, grep_query::GrepQuery, CliTing};
use cjin_ting::{Declaration, NotYetWhy, TingError};
use std::collections::BTreeMap;

impl CliTing {
    pub(crate) fn grep_batch(
        &self,
        query: &GrepQuery<'_>,
        batch: &[String],
        todo: &mut Vec<Vec<String>>,
        out: &mut BTreeMap<String, Vec<Declaration>>,
        cut: &mut GrepCut,
    ) -> Result<(), TingError> {
        let pattern = format!(r"{}({})\b", query.before, batch.iter().map(|n| escape(n)).collect::<Vec<_>>().join("|"));
        let mut args = vec!["grep", "--json", pattern.as_str()];
        if !query.under.is_empty() {
            args.extend(["--in", query.under]);
        }
        args.push("-p");
        let text = match self.run(&args, None, query.until) {
            Ok(text) => text,
            Err(TingError::NotYet { why: NotYetWhy::Silent(_), .. }) if !cut.failed.is_empty() => {
                cut.partial = true;
                return Ok(());
            }
            Err(error) => return Err(error),
        };
        let words = (!query.declares).then_some(batch);
        let answer = crate::parse_grep::parse_grep(&text, words)?;
        if answer.truncated {
            if batch.len() == 1 {
                return self.split_capped(&pattern, query.under, words, query.until, out, cut);
            }
            let (first, second) = batch.split_at(batch.len() / 2);
            todo.push(first.to_vec());
            todo.push(second.to_vec());
            return Ok(());
        }
        for (name, found) in answer.found {
            if let Some(list) = out.get_mut(&name) {
                list.push(found);
            }
        }
        Ok(())
    }
}
