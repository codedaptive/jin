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
        for (source, kind) in listing_sources(configs) {
            let draft = self.missing.has_listing_draft(&source);
            if !draft && (result.is_err() || !refused.visited.contains(&source)) {
                continue;
            }
            match self.record_listing(&source, kind, Ok(refused), relisted, draft) {
                Err(error) => result = result.and(Err(error)),
                Ok(Some(why)) if result.is_ok() => self.skip_listing(source, why, refused),
                _ => {}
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

    pub(crate) fn note_listing_drafts(
        &self, configs: &[RunnerConfig], discovery: Result<&Refused, &str>,
    ) -> Result<(), RunFault> {
        let mut result = Ok(());
        for (source, kind) in listing_sources(configs) {
            if self.missing.has_listing_draft(&source) {
                result = result.and(self.record_listing(&source, kind, discovery, &[], true).map(|_| ()));
            }
        }
        result
    }

    fn record_listing(
        &self, source: &str, kind: &str, discovery: Result<&Refused, &str>, relisted: &[String], draft: bool,
    ) -> Result<Option<String>, RunFault> {
        let refused = match listing_action(discovery, source, draft) {
            ListingAction::Skip => return Ok(None),
            ListingAction::Note(why) => {
                self.note_listing(source, Some(why), (None, None), false)?;
                return Ok(None);
            }
            ListingAction::Record(found) => found,
        };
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

fn listing_sources(configs: &[RunnerConfig]) -> impl Iterator<Item = (String, &str)> {
    configs.iter().flat_map(|runner| runner.roots.iter().map(move |root| {
        (source_key(&runner.name, &root.path), runner.kind.as_str())
    }))
}

enum ListingAction<'a> {
    Skip,
    Note(&'a str),
    Record(&'a Refused),
}

fn listing_action<'a>(discovery: Result<&'a Refused, &'a str>, source: &str, draft: bool) -> ListingAction<'a> {
    let refused = match discovery {
        Ok(found) => found,
        Err(reason) => return ListingAction::Note(reason),
    };
    match terminal_reason(refused, source) {
        None => ListingAction::Record(refused),
        Some(_) if !draft || refused.stopped.as_ref().is_some_and(|(root, ..)| root == source) => ListingAction::Skip,
        Some(why) => ListingAction::Note(why),
    }
}

fn terminal_reason<'a>(refused: &'a Refused, source: &str) -> Option<&'a str> {
    refused.stopped.as_ref().filter(|(root, ..)| root == source).map(|(_, reason, _)| reason.as_str())
        .or_else(|| refused.unkept.iter().find(|(root, ..)| root == source).map(|(_, reason, _)| reason.as_str()))
}

#[cfg(test)]
#[path = "remember_listings_tests.rs"]
mod tests;
