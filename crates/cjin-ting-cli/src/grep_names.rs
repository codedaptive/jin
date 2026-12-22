use crate::{cut_short::cut_short, grep_cut::GrepCut, CliTing};
use cjin_ting::{Declaration, NotYetWhy, TingError};
use std::collections::BTreeMap;
use std::time::Instant;

struct GrepQuery<'a> {
    under: &'a str,
    before: &'a str,
    declares: bool,
    until: Option<Instant>,
}

const NAMES_AT_ONCE: usize = 100;

const PATTERN_BYTES: usize = 16 * 1024;

fn escape(name: &str) -> String {
    name.chars().map(|c| if c.is_alphanumeric() || c == '_' { c.to_string() } else { format!("\\{c}") }).collect()
}

impl CliTing {
    pub(crate) fn grep_names(&self, names: &[String], under: &str, before: &str, declares: bool, until: Option<std::time::Instant>)
        -> Result<std::collections::BTreeMap<String, Vec<Declaration>>, TingError> {
        let mut out: std::collections::BTreeMap<String, Vec<Declaration>> = names.iter().map(|n| (n.clone(), Vec::new())).collect();
        let query = GrepQuery { under, before, declares, until };
        let mut cut = GrepCut::default();
        let mut todo = batches(names);
        while let Some(batch) = todo.pop() {
            self.grep_batch(&query, &batch, &mut todo, &mut out, &mut cut)?;
            if cut.partial {
                break;
            }
        }
        if !cut.failed.is_empty() {
            return Err(TingError::NotReady(cut_short(&cut.failed, declares, names, cut.partial)));
        }
        for list in out.values_mut() {
            list.sort_by(|a, b| (&a.path, &a.qualified).cmp(&(&b.path, &b.qualified)));
            list.dedup();
        }
        Ok(out)
    }

    fn grep_batch(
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

fn batches(names: &[String]) -> Vec<Vec<String>> {
    let mut todo: Vec<Vec<String>> = Vec::new();
    let mut batch: Vec<String> = Vec::new();
    let mut size = 0;
    let mut wanted: Vec<&String> = names.iter().collect();
    wanted.sort();
    wanted.dedup();
    for name in wanted {
        if !batch.is_empty() && (size + name.len() > PATTERN_BYTES || batch.len() == NAMES_AT_ONCE) {
            todo.push(std::mem::take(&mut batch));
            size = 0;
        }
        size += name.len() + 1;
        batch.push(name.clone());
    }
    if !batch.is_empty() {
        todo.push(batch);
    }
    todo
}
