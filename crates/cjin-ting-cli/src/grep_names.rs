use crate::{cut_short::cut_short, grep_cut::GrepCut, grep_query::GrepQuery, CliTing};
use cjin_ting::{Declaration, TingError};

const NAMES_AT_ONCE: usize = 100;

const PATTERN_BYTES: usize = 16 * 1024;

pub(crate) fn escape(name: &str) -> String {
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
