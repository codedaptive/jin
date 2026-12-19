use super::place_names::is_method;
use cjin_ting::{Ting, TingError};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::OnceLock;

pub(super) type Paths = BTreeMap<String, Vec<String>>;

pub(super) fn ask_ting(
    ting: &dyn Ting, names: &[String], unders: &[String], roots: &BTreeSet<&str>, failed: &OnceLock<TingError>,
) -> Option<(Paths, Paths)> {
    if failed.get().is_some() { return None; }
    let collect = |ask: &dyn Fn(&str) -> Result<Paths, TingError>| {
        let mut out = Paths::new();
        for under in unders {
            match ask(under) {
                Ok(found) => for (name, paths) in found {
                    out.entry(name).or_default().extend(paths);
                },
                Err(e) if !roots.contains(under.as_str()) && e.to_string().contains("nothing indexed under") => {}
                Err(e) => {
                    let _ = failed.set(e);
                    return None;
                }
            }
        }
        Some(out)
    };
    let declared = collect(&|under| {
        Ok(ting.declared_all(names, under)?.into_iter().map(|(name, at)| {
            (name, at.into_iter().filter(|d| !is_method(&d.qualified)).map(|d| d.path).collect())
        }).collect())
    })?;
    let mentioned = collect(&|under| ting.mentioned_all(names, under)).unwrap_or_default();
    Some((declared, mentioned))
}
