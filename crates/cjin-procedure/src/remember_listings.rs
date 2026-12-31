use crate::keyed_listing_note::keyed_listing_note;
use crate::prove::Run;
use cjin_cases::{source_key, FileRoles, RunnerConfig};
use cjin_discovery::{save_listing_note, Refused};
use cjin_runner::RunFault;

impl Run<'_> {
    pub(crate) fn remember_listings(
        &mut self, configs: &[RunnerConfig], refused: &Refused, relisted: &[String],
    ) -> Result<(), RunFault> {
        for runner in configs {
            for target in &runner.roots {
                let source = source_key(&runner.name, &target.path);
                if !refused.visited.contains(&source) || refused.stopped.as_ref().is_some_and(|(root, _, _)| root == &source)
                    || refused.unkept_root(&source) {
                    continue;
                }
                self.record_listing(source, &runner.kind, refused, relisted)?;
            }
        }
        if let (Some(first), Some((cut, ..))) = (&refused.fatal_source, &refused.stopped) {
            for source in refused.failed.iter().skip_while(|root| *root != first).skip(1).take_while(|root| *root != cut) {
                self.unkept_listings.remove(source);
                self.skipped_listings.insert(source.clone());
            }
        }
        Ok(())
    }

    fn record_listing(&mut self, source: String, kind: &str, refused: &Refused, relisted: &[String]) -> Result<(), RunFault> {
        let world = self.world;
        let failed = refused.failed.contains(&source);
        let key = refused.inventory_keys.get(&source).or_else(|| {
            refused.failed_inventories.iter().rev().find(|inv| inv.source == source).map(|inv| &inv.key)
        });
        if refused.not_kept(&source, kind) || failed && key.is_none() {
            let why = refused.listing_why(&source);
            save_listing_note::<RunFault>(world.store, |_| None, &source, Some(&why), None, |_| Ok(None))?;
            if failed && !refused.faulted.iter().any(|(root, _)| root == &source) {
                self.unkept_listings.insert(source.clone(), why);
            }
            self.skipped_listings.insert(source);
            return Ok(());
        }
        if refused.stopped.is_some() && !failed && !relisted.contains(&source) {
            return Ok(());
        }
        self.note_listing(
            &source,
            failed.then(|| refused.listing_why(&source)).as_deref(),
            (refused.roles.get(&source), key.map(String::as_str)),
            refused.stopped.is_some(),
        )
    }

    fn note_listing(
        &self, source: &str, why: Option<&str>, (roles, key): (Option<&FileRoles>, Option<&str>), stopped: bool,
    ) -> Result<(), RunFault> {
        let (world, states) = (self.world, &self.scope.states);
        match roles.filter(|_| stopped) {
            Some(roles) => save_listing_note(
                world.store, |root| Some(states.code_hash(&[root.to_owned()])), source, why, key,
                |_| Ok(Some((roles.note_field(), cjin_rows::NO_READS.into()))),
            ),
            None => keyed_listing_note(world.store, world.repo, world.top, states, source, why, (roles, key)),
        }
    }
}
