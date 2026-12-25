use crate::{readable, Observation, Observed};

pub fn clearing<E: std::fmt::Display>(
    seen: &Observed,
    lost: bool,
    output: impl Fn(&str) -> Result<Option<String>, E>,
) -> Result<Vec<&Observation>, E> {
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
