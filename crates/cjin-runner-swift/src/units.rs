use crate::{dumped, inside_top, manifest};
use cjin_runner::RunFault;
use std::collections::BTreeMap;
use std::path::Path;

pub fn units(top: &Path, roots: &[String], program: Option<&str>, scratch: &Path)
    -> Result<Vec<(String, String, Vec<String>, bool)>, RunFault> {
    let mut read: BTreeMap<String, manifest::Manifest> = BTreeMap::new();
    let mut out = Vec::new();
    for root in roots {
        let found = dumped(top, root, program, scratch, &mut read)?;
        for place in &found.places {
            let mut deps: Vec<String> = place.deps.iter()
                .filter_map(|d| found.places.iter().find(|p| &p.name == d)).map(|p| p.folder.clone()).collect();
            for (product, identity) in &place.products {
                for (_, path) in manifest::locals_for(&found.locals, product, identity.as_deref()) {
                    let Some(local) = inside_top(top, Path::new(path))? else { continue };
                    let other = match dumped(top, &local, program, scratch, &mut read) {
                        Ok(other) => other,
                        Err(RunFault::Failed(_)) => continue,
                        Err(stop) => return Err(stop),
                    };
                    let Some((_, targets)) = other.products.iter().find(|(name, _)| name == product) else { continue };
                    deps.extend(targets.iter().filter_map(|t| other.places.iter().find(|p| p.library && &p.name == t)).map(|p| p.folder.clone()));
                }
            }
            deps.sort();
            deps.dedup();
            out.push((place.name.clone(), place.folder.clone(), deps, place.test));
        }
    }
    Ok(out)
}
