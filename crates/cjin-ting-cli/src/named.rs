//! Direct dependents counted among files named by short patterns, one call to a question (ruling 70).
use crate::{parse_reach, CliTing};
use cjin_ting::{Reach, TingError};

/// The longest filter one call is given.
const FILTER_BYTES: usize = 64 * 1024;

/// `parts` (each a file-name pattern such as `*_tests.rs`, matched at any depth, or a path, matched at any depth by
/// its whole trailing parts) as the fewest filters Ting takes, each `{a,b,…}` under 64 KB; a single part as itself.
pub fn named_filters(parts: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    let mut batch: Vec<&str> = Vec::new();
    let mut size = 0;
    for part in parts {
        if !batch.is_empty() && size + part.len() + 1 > FILTER_BYTES {
            out.push(braced(&batch));
            batch.clear();
            size = 0;
        }
        size += part.len() + 1;
        batch.push(part);
    }
    if !batch.is_empty() {
        out.push(braced(&batch));
    }
    out
}

fn braced(parts: &[&str]) -> String {
    if parts.len() == 1 { parts[0].to_string() } else { format!("{{{}}}", parts.join(",")) }
}

impl CliTing {
    /// `ccting affected --depth 1` from `files`, counting as found only the files `filters` match (from
    /// `named_filters`): one call per filter. Ting's note that depth 1 cut the walk short is that choice, not a gap,
    /// and is dropped. Also how many calls were made.
    pub fn dependents_named(&self, files: &[String], filters: &[String]) -> Result<(Reach, usize), TingError> {
        let mut reach = Reach::default();
        if files.is_empty() {
            return Ok((reach, 0));
        }
        for filter in filters {
            let found = parse_reach(&self.run(&["affected", "--json", "--depth", "1", "--filter", filter, "-p"], Some(files))?)?;
            reach.tests.extend(found.tests);
            reach.uncertain.extend(found.uncertain);
            reach.notes.extend(found.notes.into_iter().filter(|note| !(note.kind == "cut-short" && note.detail.contains("depth"))));
            reach.stale.extend(found.stale);
        }
        reach.stale.sort();
        reach.stale.dedup();
        reach.complete = reach.notes.is_empty();
        Ok((reach, filters.len()))
    }
}
