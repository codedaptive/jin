use super::place_names::is_method;
use cjin_ting::Ting;
use std::cell::Cell;
use std::collections::BTreeMap;

pub(super) fn ask_ting(
    ting: &dyn Ting, names: &[String], declares: bool, unders: &[String], root: &str, ours: impl Fn(&str) -> bool, failed: &Cell<bool>,
) -> Option<BTreeMap<String, Vec<String>>> {
    let mut out: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for under in unders {
        if failed.get() {
            return None;
        }
        let answer = if declares {
            ting.declared_all(names, under).map(|found| found.into_iter().map(|(name, at)| {
                (name, at.into_iter().filter(|d| !is_method(&d.qualified)).map(|d| d.path).collect())
            }).collect())
        } else {
            ting.mentioned_all(names, under)
        };
        match answer {
            Ok(found) => for (name, paths) in found {
                out.entry(name).or_default().extend(paths.into_iter().filter(|p| ours(p)));
            },
            Err(e) if under != root && e.to_string().contains("nothing indexed under") => {}
            Err(_) => failed.set(true),
        }
    }
    (!failed.get()).then_some(out)
}
