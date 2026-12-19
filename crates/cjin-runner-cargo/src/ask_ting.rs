use super::place_names::is_method;
use cjin_ting::{NotReady, Ting, TingError};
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
        match ask_under(ting, names, declares, under) {
            Ok(found) => for (name, paths) in found {
                out.entry(name).or_default().extend(paths.into_iter().filter(|p| ours(p)));
            },
            Err(e) if under != root && e.to_string().contains("nothing indexed under") => {}
            Err(e) => {
                let _ = failed.set(e);
                return None;
            }
        }
    }
    Some(out)
}

fn ask_under(
    ting: &dyn Ting, names: &[String], declares: bool, under: &str,
) -> Result<BTreeMap<String, Vec<String>>, TingError> {
    let answer = if declares {
        ting.declared_all(names, under).map(|found| found.into_iter().map(|(name, at)| {
            (name, at.into_iter().filter(|d| !is_method(&d.qualified)).map(|d| d.path).collect())
        }).collect())
    } else {
        ting.mentioned_all(names, under)
    };
    let Err(TingError::NotReady(NotReady::CutShort(_))) = answer else { return answer };
    if names.len() <= 1 {
        return Ok(BTreeMap::new());
    }
    let (left, right) = names.split_at(names.len() / 2);
    let mut found = ask_under(ting, left, declares, under)?;
    found.extend(ask_under(ting, right, declares, under)?);
    Ok(found)
}
