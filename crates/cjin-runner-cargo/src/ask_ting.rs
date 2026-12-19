use super::place_names::is_method;
use cjin_ting::{Ting, TingError};
use std::collections::BTreeMap;
use std::sync::OnceLock;

type Paths = BTreeMap<String, Vec<String>>;

pub(super) fn ask_ting(
    ting: &dyn Ting, names: &[String], unders: &[String], root: &str, failed: &OnceLock<TingError>,
) -> Option<(Paths, Paths)> {
    if failed.get().is_some() { return None; }
    let mut declared = Paths::new();
    let mut mentioned = Paths::new();
    for under in unders {
        let collect = |answer: Result<Paths, TingError>, out: &mut Paths| {
            match answer {
                Ok(found) => for (name, paths) in found {
                    out.entry(name).or_default().extend(paths);
                },
                Err(e) if under != root && e.to_string().contains("nothing indexed under") => {}
                Err(e) => {
                    let _ = failed.set(e);
                    return None;
                }
            }
            Some(())
        };
        let declarations = ting.declared_all(names, under).map(|found| found.into_iter().map(|(name, at)| {
            (name, at.into_iter().filter(|d| !is_method(&d.qualified)).map(|d| d.path).collect())
        }).collect());
        collect(declarations, &mut declared)?;
        if collect(ting.mentioned_all(names, under), &mut mentioned).is_none() {
            return Some((declared, Paths::new()));
        }
    }
    Some((declared, mentioned))
}
