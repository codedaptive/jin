use crate::{readable, Observation, Recorded};

pub fn clearing<E: std::fmt::Display>(
    seen: &[Recorded],
    lost: bool,
    output: impl Fn(&str) -> Result<Option<String>, E>,
) -> Result<Vec<&Observation>, E> {
    let mut kept = Vec::new();
    for record in seen {
        let Recorded::Read(record) = record else { continue };
        if readable(lost, || output(&record.id))? {
            kept.push(record);
        }
    }
    Ok(kept)
}
