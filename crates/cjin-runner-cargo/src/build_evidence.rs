use crate::compilation::Compilation;
use cjin_rows::RunEvidence;
use std::{collections::HashMap, path::PathBuf, sync::Arc};

#[derive(Default)]
pub(super) struct BuildEvidence {
    pub(super) by_image: HashMap<PathBuf, Arc<RunEvidence>>,
    pub(super) by_root: HashMap<String, Arc<RunEvidence>>,
}

impl BuildEvidence {
    pub(super) fn record_images(&mut self, units: &[Compilation], evidence: &Arc<RunEvidence>) {
        for unit in units.iter().filter(|unit| !unit.fresh) {
            self.by_image.insert(unit.image.clone(), Arc::clone(evidence));
        }
    }

    pub(super) fn publish_listing(&mut self, roots: &[String], for_listing: bool, evidence: Option<&Arc<RunEvidence>>) {
        for root in roots {
            if let (true, Some(trace)) = (for_listing, evidence) {
                self.by_root.insert(root.clone(), Arc::clone(trace));
            } else {
                self.by_root.remove(root);
            }
        }
    }
}
