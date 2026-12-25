use crate::{cut_short::cut_short, grep_cut::GrepCut, grep_query::GrepQuery, CliTing};
use cjin_ting::{Declaration, NotReady, TingError};
use std::collections::{BTreeMap, BTreeSet};

const NAMES_AT_ONCE: usize = 100;

const PATTERN_BYTES: usize = 16 * 1024;

pub(crate) fn escape(name: &str) -> String {
    name.chars().map(|c| if c.is_alphanumeric() || c == '_' { c.to_string() } else { format!("\\{c}") }).collect()
}

impl CliTing {
    pub(crate) fn grep_names(&self, names: &[String], under: &str, before: &str, declares: bool, until: Option<std::time::Instant>)
        -> Result<BTreeMap<String, Result<Vec<Declaration>, NotReady>>, TingError> {
        let mut out: BTreeMap<String, Vec<Declaration>> = names.iter().map(|n| (n.clone(), Vec::new())).collect();
        let query = GrepQuery { under, before, declares, until };
        let mut cut = GrepCut::default();
        let mut todo = batches(names);
        let mut unrun = BTreeSet::new();
        while let Some(batch) = todo.pop() {
            self.grep_batch(&query, &batch, &mut todo, &mut out, &mut cut)?;
            if cut.partial {
                unrun.extend(batch.into_iter().chain(std::mem::take(&mut todo).into_iter().flatten()));
                break;
            }
        }
        Ok(out.into_iter().map(|(name, found)| {
            let answer = placed(&name, found, &cut, &unrun, declares);
            (name, answer)
        }).collect())
    }
}

fn placed(name: &str, mut found: Vec<Declaration>, cut: &GrepCut, unrun: &BTreeSet<String>, declares: bool)
    -> Result<Vec<Declaration>, NotReady> {
    let names = [name.to_string()];
    if let Some(leaves) = cut.failed.get(name) {
        return Err(cut_short(leaves, declares, &names, cut.partial));
    }
    if unrun.contains(name) {
        return Err(cut_short(&BTreeSet::new(), declares, &names, true));
    }
    found.sort_by(|a, b| (&a.path, &a.qualified).cmp(&(&b.path, &b.qualified)));
    found.dedup();
    Ok(found)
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
