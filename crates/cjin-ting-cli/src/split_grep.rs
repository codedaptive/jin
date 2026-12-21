use crate::{parse_grep::parse_grep, CliTing};
use cjin_ting::{Declaration, NotYetWhy, TingError};
use std::collections::BTreeSet;
use std::path::Path;
use std::time::Instant;

impl CliTing {
    pub(crate) fn split_grep(
        &self,
        pattern: &str,
        under: &str,
        words: Option<&[String]>,
        until: Option<Instant>,
        failed: &mut BTreeSet<String>,
        partial: &mut bool,
    ) -> Result<Vec<(String, Declaration)>, TingError> {
        let split = |of: &str| children(&self.top, of).filter(|paths| !paths.is_empty());
        let Some(mut paths) = split(under) else {
            failed.insert(under.to_string());
            return Ok(Vec::new());
        };
        let mut found = Vec::new();
        while let Some(path) = paths.pop() {
            let args = ["grep", "--json", pattern, "--in", path.as_str(), "-p"];
            let text = match self.run(&args, None, until) {
                Ok(text) => text,
                Err(TingError::NotYet { why: NotYetWhy::Silent(_), .. }) if !failed.is_empty() => {
                    *partial = true;
                    break;
                }
                Err(TingError::Other(why)) if why.contains("nothing indexed under") && !self.must_end() => continue,
                Err(error) => return Err(error),
            };
            let answer = parse_grep(&text, words)?;
            found.extend(answer.found);
            if answer.truncated {
                let Some(nested) = split(&path) else {
                    failed.insert(path);
                    continue;
                };
                paths.extend(nested);
            }
        }
        Ok(found)
    }
}

fn children(top: &Path, of: &str) -> Option<Vec<String>> {
    let folder = top.join(of);
    if !folder.symlink_metadata().ok()?.is_dir() {
        return None;
    }
    let mut children = Vec::new();
    for entry in std::fs::read_dir(folder).ok()? {
        let name = entry.ok()?.file_name().into_string().ok()?;
        children.push(if of.is_empty() { name } else { format!("{of}/{name}") });
    }
    children.sort();
    Some(children)
}
