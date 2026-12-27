// codechi:test zit
#![cfg(windows)]

fn started(program: &str, merged: bool) -> Option<String> {
    let command = procio::Cmd { args: vec!["-vV".into()], ..procio::Cmd::new(program) };
    let result = if merged { cjin_runner::run_bounded_merged(&command) } else { cjin_runner::run_bounded(&command) };
    result.err().map(|met| met.fault.error(&met.cause))
}

#[test]
fn a_tool_that_cannot_start_on_windows_is_the_tool_fault_naming_it() {
    let dir = tempfile::tempdir().unwrap();
    let missing = dir.path().join("absent-tool.exe").display().to_string();
    let not_a_program = dir.path().join("not-a-program.exe");
    std::fs::write(&not_a_program, "plain text, no program").unwrap();
    let not_a_program = not_a_program.display().to_string();
    for merged in [false, true] {
        assert_eq!(
            started(&missing, merged).as_deref(),
            Some(format!(
                "4:{missing}: {missing} -vV: not installed\ntool fault: tool-missing; slower path: {missing} installed, then the same command"
            ).as_str()),
            "missing merged={merged}"
        );
        let failed = started(&not_a_program, merged).unwrap_or_default();
        let (first, second) = failed.split_once('\n').unwrap_or((failed.as_str(), ""));
        assert!(first.starts_with(&format!("4:{not_a_program}: {not_a_program} -vV: ")), "{failed}");
        assert!(first.contains("(os error "), "{failed}");
        assert_eq!(
            second,
            format!("tool fault: tool-failed; slower path: {not_a_program} -vV run by hand until it answers, then the same command"),
            "not a program merged={merged}"
        );
    }
}
