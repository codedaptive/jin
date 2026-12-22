use crate::{place::Place, tracked::Tracked};
use std::collections::HashMap;

pub(crate) fn parse_tracked(records: &[String]) -> Result<Vec<Tracked>, String> {
    let mut entries: Vec<Tracked> = Vec::new();
    let mut positions: HashMap<&str, usize> = HashMap::new();
    for record in records {
        let (path, mode, id, place) = entry(record).ok_or("ls-files gave an entry that cannot be read")?;
        if let Some(&at) = positions.get(path) {
            entries[at].place = entries[at].place.max(place);
        } else {
            positions.insert(path, entries.len());
            entries.push(Tracked { path: path.replace('\\', "/"), mode: mode.into(), id: id.into(), place });
        }
    }
    Ok(entries)
}

fn entry(record: &str) -> Option<(&str, &str, &str, Place)> {
    let (header, path) = record.split_once('\t')?;
    let mut fields = header.split(' ');
    let place = match fields.next()? {
        "H" | "M" => Place::CheckedOut,
        "S" => Place::LeftOut,
        "R" => Place::Missing,
        _ => return None,
    };
    let mode = fields.next().filter(|mode| matches!(*mode, "100644" | "100755" | "120000" | "160000"))?;
    let id = fields.next().filter(|id| !id.is_empty())?;
    fields.next().filter(|stage| !stage.is_empty())?;
    if fields.next().is_some() || path.is_empty() { return None; }
    Some((path, mode, id, place))
}
