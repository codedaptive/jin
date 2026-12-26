pub fn newest_read<'a>(label: &str, history: &'a [cjin_store::Recorded]) -> &'a cjin_store::Observation {
    match history.last() {
        Some(cjin_store::Recorded::Read(read)) => read,
        Some(cjin_store::Recorded::Damaged(damaged)) => {
            panic!("{label}: newest record {} is damaged: {}", damaged.id, damaged.reason)
        }
        None => panic!("{label}: no observations"),
    }
}
