use crate::{cut_short::cut_short, CliTing};
use cjin_ting::{Declaration, NotYetWhy, TingError};
use std::collections::BTreeSet;

const NAMES_AT_ONCE: usize = 100;

const PATTERN_BYTES: usize = 16 * 1024;

fn escape(name: &str) -> String {
    name.chars().map(|c| if c.is_alphanumeric() || c == '_' { c.to_string() } else { format!("\\{c}") }).collect()
}

impl CliTing {
    pub(crate) fn grep_names(&self, names: &[String], under: &str, before: &str, declares: bool, until: Option<std::time::Instant>)
        -> Result<std::collections::BTreeMap<String, Vec<Declaration>>, TingError> {
        let mut out: std::collections::BTreeMap<String, Vec<Declaration>> = names.iter().map(|n| (n.clone(), Vec::new())).collect();
        let mut failed = BTreeSet::new();
        let mut partial = false;
        let mut todo = batches(names);
        while let Some(batch) = todo.pop() {
            let pattern = format!(r"{before}({})\b", batch.iter().map(|n| escape(n)).collect::<Vec<_>>().join("|"));
            let mut args = vec!["grep", "--json", pattern.as_str()];
            if !under.is_empty() {
                args.extend(["--in", under]);
            }
            args.push("-p");
            let text = match self.run(&args, None, until) {
                Ok(text) => text,
                Err(TingError::NotYet { why: NotYetWhy::Silent(_), .. }) if !failed.is_empty() => {
                    partial = true;
                    break;
                }
                Err(error) => return Err(error),
            };
            let answer = crate::parse_grep::parse_grep(&text, if declares { None } else { Some(&batch) })?;
            if answer.truncated && batch.len() > 1 {
                let (first, second) = batch.split_at(batch.len() / 2);
                todo.push(first.to_vec());
                todo.push(second.to_vec());
                continue;
            }
            if answer.truncated {
                self.split_capped(
                    &pattern,
                    under,
                    if declares { None } else { Some(&batch) },
                    until,
                    &mut out,
                    &mut failed,
                    &mut partial,
                )?;
                if partial {
                    break;
                }
                continue;
            }
            for (name, found) in answer.found {
                if let Some(list) = out.get_mut(&name) {
                    list.push(found);
                }
            }
        }
        if !failed.is_empty() {
            return Err(TingError::NotReady(cut_short(&failed, declares, names, partial)));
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
