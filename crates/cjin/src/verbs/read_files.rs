use super::file_reads::FileReads;
use super::not_known::NotKnown;
use super::not_known_reason::Reason;
use crate::store_call::StoreCall;
use cjin_store::{Paths, Unusable};
use std::collections::BTreeSet;

type Entry = (String, String);

pub(super) fn read_files(
    paths: &dyn Paths,
    files: &[Entry],
    call: &StoreCall,
    budget_passed: &dyn Fn() -> bool,
    then: &mut dyn FnMut(&[Entry]) -> Result<(), String>,
) -> Result<FileReads, String> {
    let mut reads = FileReads::default();
    if call.unusable() {
        reads.not_known = NotKnown::all(files, Reason::StoreUnusable);
        return Ok(reads);
    }
    let mut seen = BTreeSet::new();
    let mut pending = files.iter().filter(|(name, _)| seen.insert(name));
    while let Some((name, hash)) = pending.next() {
        match read_one(paths, name, hash, &mut reads.not_known, then) {
            Ok(entries) if !call.unusable() => {
                reads.stored.extend(entries.into_iter().map(|(test, key)| (name.clone(), test, key)));
                continue;
            }
            Ok(_) => {}
            Err(e) if Unusable::of(&e).is_some() => call.missing(&e),
            Err(e) => return Err(e),
        }
        if budget_passed() {
            let unchecked = std::iter::once(name).chain(pending.map(|(path, _)| path));
            reads.not_known.extend(unchecked.map(|path| NotKnown {
                path: path.clone(),
                reason: Reason::NotChecked,
            }));
        } else {
            reads.stored.clear();
            reads.not_known = NotKnown::all(files, Reason::StoreUnusable);
        }
        break;
    }
    Ok(reads)
}

fn read_one(
    paths: &dyn Paths,
    name: &str,
    hash: &str,
    not_known: &mut Vec<NotKnown>,
    then: &mut dyn FnMut(&[Entry]) -> Result<(), String>,
) -> Result<Vec<Entry>, String> {
    let mut entries: Vec<_> = paths.tests_for_paths(name, Some(hash))?.into_iter().collect();
    if entries.is_empty() {
        let reason = if paths.tests_for_paths(name, None)?.is_empty() { Reason::Never } else { Reason::Changed };
        not_known.push(NotKnown { path: name.to_owned(), reason });
    } else {
        entries.dedup_by(|a, b| a.0 == b.0);
        then(&entries)?;
    }
    Ok(entries)
}
