use crate::{clearing, forgettable, Observation, Recorded, RunnerKinds};

pub fn pooled_forgettable<'a, E: std::fmt::Display>(
    kinds: &RunnerKinds,
    name: &str,
    groups: &'a [(bool, Vec<Recorded>)],
    output: impl Fn(&Observation) -> Result<Option<String>, E>,
) -> Result<Vec<&'a Observation>, E> {
    let mut kept = Vec::new();
    for (lost, records) in groups {
        for record in records {
            let Recorded::Read(observation) = record else { continue };
            kept.extend(clearing(std::slice::from_ref(record), *lost, |_| output(observation))?);
        }
    }
    forgettable(kinds, name, &kept, &output)
}

#[cfg(test)]
#[path = "pooled_forgettable_tests.rs"]
mod tests;
