/// runners-launchers declares each of these programs in jin.toml, so a machine without one gets "not available" first.
pub fn available(programs: &[&str]) {
    for program in programs {
        assert!(procio::which(program).is_some(), "could not finish: {program} is not on PATH");
    }
}
