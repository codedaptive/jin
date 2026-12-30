use crate::keyed_listing_note::keyed_listing_note;
use crate::prove::Run;
use cjin_cases::{source_key, FileRoles, RunnerConfig};
use cjin_discovery::{save_listing_note, Refused};
use cjin_runner::RunFault;

impl Run<'_> {
    pub(crate) fn remember_listings(
        &mut self, configs: &[RunnerConfig], refused: &Refused, relisted: &[String],
    ) -> Result<(), RunFault> {
        let mut result = Ok(());
        for runner in configs {
            for target in &runner.roots {
                let source = source_key(&runner.name, &target.path);
                let draft = self.missing.has_listing_draft(&source);
                if !draft && (result.is_err() || !refused.visited.contains(&source)) {
                    continue;
                }
                match self.record_listing(&source, &runner.kind, refused, relisted, draft) {
                    Err(error) => result = result.and(Err(error)),
                    Ok(Some(why)) if result.is_ok() => self.skip_listing(source, why, refused),
                    _ => {}
                }
            }
        }
        result?;
        if let (Some(first), Some((cut, ..))) = (&refused.fatal_source, &refused.stopped) {
            for source in refused.failed.iter().skip_while(|root| *root != first).skip(1).take_while(|root| *root != cut) {
                self.unkept_listings.remove(source);
                self.skipped_listings.insert(source.clone());
            }
        }
        Ok(())
    }

    fn skip_listing(&mut self, source: String, why: String, refused: &Refused) {
        if refused.failed.contains(&source) && !refused.faulted.iter().any(|(root, _)| root == &source) {
            self.unkept_listings.insert(source.clone(), why);
        }
        self.skipped_listings.insert(source);
    }

    pub(crate) fn note_listing_drafts(&self, configs: &[RunnerConfig], refused: Option<&Refused>) -> Result<(), RunFault> {
        let mut result = Ok(());
        for runner in configs {
            for target in &runner.roots {
                let source = source_key(&runner.name, &target.path);
                if !self.missing.has_listing_draft(&source) {
                    continue;
                }
                result = result.and(match refused {
                    Some(found) => self.record_listing(&source, &runner.kind, found, &[], true).map(|_| ()),
                    None => save_listing_note(self.missing, |_| None, &source, None, None, |_| Ok(None)),
                });
            }
        }
        result
    }

    fn record_listing(
        &self, source: &str, kind: &str, refused: &Refused, relisted: &[String], draft: bool,
    ) -> Result<Option<String>, RunFault> {
        if let Some(why) = terminal_reason(refused, source) {
            if draft {
                self.note_listing(source, Some(why), (None, None), true)?;
            }
            return Ok(None);
        }
        let failed = refused.failed.iter().any(|root| root == source);
        let key = refused.inventory_keys.get(source).or_else(|| {
            refused.failed_inventories.iter().rev().find(|inv| inv.source == source).map(|inv| &inv.key)
        });
        if refused.not_kept(source, kind) || failed && key.is_none() {
            let why = refused.listing_why(source);
            save_listing_note::<RunFault>(self.missing, |root| draft.then(|| self.scope.states.code_hash(&[root.to_owned()])),
                source, Some(&why), None, |_| Ok(None))?;
            return Ok(Some(why));
        }
        if !draft && refused.stopped.is_some() && !failed && !relisted.iter().any(|root| root == source) {
            return Ok(None);
        }
        self.note_listing(
            source, failed.then(|| refused.listing_why(source)).as_deref(),
            (refused.roles.get(source), key.map(String::as_str)), refused.stopped.is_some(),
        )?;
        Ok(None)
    }

    fn note_listing(
        &self, source: &str, why: Option<&str>, (roles, key): (Option<&FileRoles>, Option<&str>), stopped: bool,
    ) -> Result<(), RunFault> {
        let (world, states) = (self.world, &self.scope.states);
        match roles.filter(|_| stopped) {
            Some(roles) => save_listing_note(
                self.missing, |root| Some(states.code_hash(&[root.to_owned()])), source, why, key,
                |_| Ok(Some((roles.note_field(), cjin_rows::NO_READS.into()))),
            ),
            None => keyed_listing_note(self.missing, world.repo, world.top, states, source, why, (roles, key)),
        }
    }
}

fn terminal_reason<'a>(refused: &'a Refused, source: &str) -> Option<&'a str> {
    refused.stopped.as_ref().filter(|(root, ..)| root == source).map(|(_, reason, _)| reason.as_str())
        .or_else(|| refused.unkept.iter().find(|(root, ..)| root == source).map(|(_, reason, _)| reason.as_str()))
}

#[cfg(test)]
#[path = "remember_listings_tests.rs"]
mod tests;
