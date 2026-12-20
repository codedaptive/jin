use procio::{Unseen, UnseenWhy::{CopyFailed, NotInjected, Protected}};
use std::{collections::BTreeMap, path::PathBuf};

pub(crate) fn unseen_of(
    unseen: &[Unseen],
    tool_copies: &BTreeMap<PathBuf, Result<String, String>>,
) -> Vec<Unseen> {
    unseen.iter().map(|entry| {
        let why = match (&entry.why, tool_copies.get(&entry.program)) {
            (Protected | NotInjected, Some(Err(error))) => CopyFailed(error.clone()),
            (Protected | NotInjected, Some(Ok(_))) => Protected,
            _ => return entry.clone(),
        };
        Unseen { program: entry.program.clone(), why }
    }).collect()
}
