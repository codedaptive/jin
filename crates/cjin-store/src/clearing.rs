use crate::{readable, Observation, Observed};

pub fn clearing<'a, E: std::fmt::Display>(
    seen: &'a Observed,
    lost: bool,
    output: impl Fn(&str) -> Result<Option<String>, E>,
) -> Result<Vec<&'a Observation>, E> {
    let records = match seen {
        Observed::Read(rows) => rows,
        Observed::Missing(history) => &history.readable,
    };
    let mut kept = Vec::new();
    for record in records {
        if readable(lost, || output(&record.id))? {
            kept.push(record);
        }
    }
    Ok(kept)
}
