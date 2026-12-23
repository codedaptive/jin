use super::place_names::is_method;
use cjin_ting::{Ting, TingError};
use std::collections::BTreeMap;
use std::sync::OnceLock;

pub(super) fn ask_ting(
    ting: &dyn Ting, names: &[String], declares: bool, unders: &[String], root: &str, ours: impl Fn(&str) -> bool, failed: &OnceLock<TingError>,
) -> Option<BTreeMap<String, Vec<String>>> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for under in unders {
        if failed.get().is_some() {
            return None;
        }
        let answer = if declares {
            ting.declared_all(names, under, cjin_runner::ting_ask_end()).map(|found| found.into_iter().map(|(name, at)| {
                (name, at.into_iter().filter(|d| !is_method(&d.qualified)).map(|d| d.path).collect())
            }).collect())
        } else {
            ting.mentioned_all(names, under, cjin_runner::ting_ask_end())
        };
        match answer {
            Ok(found) => for (name, paths) in found {
                out.entry(name).or_default().extend(paths.into_iter().filter(|p| ours(p)));
            },
            Err(TingError::NothingIndexedUnder(_)) if under != root => {}
            Err(e) => {
                let _ = failed.set(e);
                return None;
            }
        }
    }
    Some(out)
}
