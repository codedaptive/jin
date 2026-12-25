use crate::{grep_cut::GrepCut, parse_grep::parse_grep, CliTing};
use cjin_ting::{Declaration, NotYetWhy, TingError};
use std::path::Path;
use std::time::Instant;

impl CliTing {
    pub(crate) fn split_grep(
        &self,
        name: &str,
        pattern: &str,
        under: &str,
        words: Option<&[String]>,
        until: Option<Instant>,
        cut: &mut GrepCut,
    ) -> Result<Vec<(String, Declaration)>, TingError> {
        let Some(mut paths) = children(&self.top, under).filter(|paths| !paths.is_empty()) else {
            cut.failed.entry(name.to_string()).or_default().insert(under.to_string());
            return Ok(Vec::new());
        };
        let mut found = Vec::new();
        while let Some(path) = paths.pop() {
            let args = ["grep", "--json", pattern, "--in", path.as_str(), "-p"];
            let text = match self.run(&args, None, until) {
                Ok(text) => text,
                Err(TingError::NotYet { why: NotYetWhy::Silent(_), .. }) if !cut.failed.is_empty() => {
                    cut.partial = true;
                    break;
                }
                Err(TingError::NothingIndexedUnder(_)) if !self.must_end() => continue,
                Err(error) => return Err(error),
            };
            let answer = parse_grep(&text, words)?;
            found.extend(answer.found);
            if answer.truncated {
                cut.failed.entry(name.to_string()).or_default().insert(path);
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
