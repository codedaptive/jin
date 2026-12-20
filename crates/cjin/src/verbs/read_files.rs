use super::file_reads::FileReads;
use super::not_known::NotKnown;
use super::not_known_reason::Reason;
use crate::store_call::StoreCall;
use cjin_store::{Paths, Unusable};
use std::collections::BTreeSet;

type Then<'a> = dyn FnMut(&[(String, String)]) -> Result<(), String> + 'a;

pub(super) fn read_files(
    paths: &dyn Paths,
    files: &[(String, String)],
    call: &StoreCall,
    then: &mut Then<'_>,
) -> Result<FileReads, String> {
    let unavailable = || FileReads {
        stored: Vec::new(),
        not_known: NotKnown::all(files, Reason::StoreUnusable),
    };
    if call.unusable() {
        return Ok(unavailable());
    }
    let mut seen = BTreeSet::new();
    let mut reads = FileReads::default();
    let mut unique = files.iter().filter(|(name, _)| seen.insert(name));
    while let Some(row @ (name, hash)) = unique.next() {
        match read_one(paths, name, hash, call, then, &mut reads) {
            Ok(()) if !call.unusable() => continue,
            Ok(()) => {}
            Err(e) if Unusable::of(&e).is_some() => call.missing(&e),
            Err(e) => return Err(e),
        }
        if !call.deadline_passed() {
            return Ok(unavailable());
        }
        reads.not_known.extend(std::iter::once(row).chain(unique).map(|(path, _)| NotKnown {
            path: path.clone(), reason: Reason::NotChecked,
        }));
        break;
    }
    Ok(reads)
}

fn read_one(
    paths: &dyn Paths,
    name: &str,
    hash: &str,
    call: &StoreCall,
    then: &mut Then<'_>,
    reads: &mut FileReads,
) -> Result<(), String> {
    let mut entries: Vec<_> = paths.tests_for_paths(name, Some(hash))?.into_iter().collect();
    if entries.is_empty() {
        let reason = if paths.tests_for_paths(name, None)?.is_empty() { Reason::Never } else { Reason::Changed };
        reads.not_known.push(NotKnown { path: name.to_owned(), reason });
        return Ok(());
    }
    entries.dedup_by(|a, b| a.0 == b.0);
    then(&entries)?;
    if !call.unusable() {
        reads.stored.extend(entries.into_iter().map(|(test, key)| (name.to_owned(), test, key)));
    }
    Ok(())
}
