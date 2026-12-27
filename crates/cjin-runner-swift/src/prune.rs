use super::{TestBuilds, remove::remove};
use crate::{Record, stale_targets::stale_targets};
use std::io;

impl TestBuilds {
    pub fn prune(&self, root: &str, now: &Record) -> io::Result<Vec<String>> {
        let mut slots = self.slots.lock().unwrap_or_else(|e| e.into_inner());
        let Some(slot) = slots.get_mut(root) else { return Ok(Vec::new()) };
        let Some(old) = slot.origin.as_ref() else { return Ok(Vec::new()) };
        let stale = stale_targets(old, now);
        let mut names: Vec<_> = stale.iter().flat_map(|(t, m)| [t.clone(), m.clone()]).collect();
        for (product, targets) in &old.products {
            if stale.iter().any(|(target, _)| targets.contains(target)) {
                names.push(product.clone());
            }
        }
        let mut failed = None;
        let walked = remove(&slot.path, &stale, &names, true, &mut failed);
        if let Some((path, error)) = failed {
            return Err(io::Error::new(error.kind(), format!("could not remove {}: {error}", path.display())));
        }
        walked.map_err(|(_, error)| error)?;
        slot.origin = None;
        Ok(stale.into_iter().map(|(target, _)| target).collect())
    }
}
