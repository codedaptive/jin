use crate::compared_outside::compared_outside;
use crate::scope::Changed;
use crate::World;
use cjin_rows::{written_name, LIST, OUT, STAT, WT};
use cjin_runner::RunFault;
use std::collections::BTreeSet;

type Read<'a> = (&'static str, &'a str, &'a str, BTreeSet<(String, String)>);

pub(crate) fn changed_readers<'a>(
    world: &'a World<'a>,
    files: impl Iterator<Item = &'a String> + 'a,
    changed: &'a Changed,
) -> impl Iterator<Item = Result<Read<'a>, RunFault>> + 'a {
    let local = files.map(String::as_str).flat_map(|file| {
        let folder = written_name(file.rsplit_once('/').map_or("", |(folder, _)| folder));
        [(WT, file, file), (STAT, file, file), (LIST, folder, file)]
    });
    let outside = changed.outside.iter().map(String::as_str)
        .filter(move |&path| compared_outside(world.rows, path))
        .map(|path| (OUT, path, path));
    local.chain(outside).map(move |(kind, name, file)| {
        let readers = world.store.readers(kind, name).map_err(|e| format!("4:{e}"))?;
        Ok((kind, name, file, readers))
    })
}
