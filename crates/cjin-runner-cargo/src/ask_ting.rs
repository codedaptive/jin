use super::place_names::is_method;
use cjin_runner::split_cut_short;
use cjin_ting::{Ting, TingError};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

type Answers = BTreeMap<String, Vec<String>>;

pub(super) fn ask_ting(
    ting: &dyn Ting, names: &[String], declares: bool, unders: &[String], root: &str, ours: impl Fn(&str) -> bool, failed: &OnceLock<TingError>,
) -> Option<(Answers, BTreeSet<String>)> {
    let mut out = Answers::new();
    let mut cut = BTreeSet::new();
    for under in unders {
        if failed.get().is_some() {
            return None;
        }
        match split_cut_short(names, &mut |batch| ask_under(ting, batch, declares, under)) {
            Ok((found, missing)) => {
                cut.extend(missing);
                for (name, paths) in found {
                    out.entry(name).or_default().extend(paths.into_iter().filter(|p| ours(p)));
                }
            }
            Err(e) if under != root && e.to_string().contains("nothing indexed under") => {}
            Err(e) => {
                let _ = failed.set(e);
                return None;
            }
        }
    }
    Some((out, cut))
}

fn ask_under(ting: &dyn Ting, names: &[String], declares: bool, under: &str) -> Result<Answers, TingError> {
    if !declares {
        return ting.mentioned_all(names, under);
    }
    ting.declared_all(names, under).map(|found| found.into_iter().map(|(name, at)| {
        (name, at.into_iter().filter(|d| !is_method(&d.qualified)).map(|d| d.path).collect())
    }).collect())
}
