pub fn available(programs: &[&str]) -> bool {
    for program in programs {
        if procio::which(program).is_none() {
            assert_ne!(std::env::var("JIN_REQUIRE_LAUNCHERS").as_deref(), Ok("1"), "missing launcher or tool: {program}");
            eprintln!("skipping launcher test: {program} is absent");
            return false;
        }
    }
    true
}
