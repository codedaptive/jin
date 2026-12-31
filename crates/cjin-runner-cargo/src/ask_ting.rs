use super::place_names::is_method;
use cjin_ting::{NotReady, Ting, TingError};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

type Answer = (BTreeMap<String, Vec<String>>, BTreeSet<String>);

pub(super) fn ask_ting(
    ting: &dyn Ting, names: &[String], declares: bool, unders: &[String],
    ours: impl Fn(&str) -> bool, left_out: impl Fn(&str) -> bool, failed: &OnceLock<TingError>,
) -> Option<Answer> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let mut cut: BTreeSet<String> = BTreeSet::new();
    let mut cut_short = false;
    for under in unders {
        if failed.get().is_some() {
            return None;
        }
        let answer = if declares {
            ting.declared_all(names, under, cjin_runner::ting_wait_end(None)).map(|found| found.into_iter().map(|(name, at)| {
                (name, at.map(|at| at.into_iter().filter(|d| !is_method(&d.qualified)).map(|d| d.path).collect()))
            }).collect())
        } else {
            ting.mentioned_all(names, under, cjin_runner::ting_wait_end(None))
        };
        match answer.and_then(|found| cjin_runner::ting_failed_name(&found).map_or(Ok(found), Err)) {
            Ok(found) => for (name, paths) in found {
                match paths {
                    Ok(paths) => out.entry(name).or_default().extend(paths.into_iter().filter(|p| ours(p))),
                    Err(_) => { cut.insert(name); }
                }
            },
            Err(e) if cjin_runner::ting_passed_over(&e, &left_out) => {
                cut_short |= matches!(e, TingError::NotReady(NotReady::CutShort(_)));
            }
            Err(e) => {
                let _ = failed.set(e);
                return None;
            }
        }
    }
    if cut_short {
        cut.extend(names.iter().cloned());
    }
    out.retain(|name, _| !cut.contains(name));
    Some((out, cut))
}

#[cfg(test)]
#[path = "ask_ting_tests.rs"]
mod tests;
