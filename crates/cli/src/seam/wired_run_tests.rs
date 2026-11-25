use super::wired_run::wired_run;
use super::{RunOutcome, SeamError};
use crate::args::RunArgs;
use crate::integration::scratch_repo::Scratch;
use crate::integration::shell_words::shell_words;

#[test]
fn wired_run_opens_nothing_when_nothing_is_to_run() {
    let rows: Vec<(&str, &str, RunArgs, bool)> = vec![
        ("a check file with a problem", "[[check]]\nid = \"demo\"\n", RunArgs::default(), true),
        (
            "no check selected",
            "[[check]]\nid = \"demo\"\nkind = \"command\"\nrun = \"sh -c 'exit 0'\"\n",
            RunArgs { selectors: vec!["other".to_string()], ..RunArgs::default() },
            false,
        ),
    ];
    for (name, file, args, problems) in rows {
        let repo = Scratch::repo();
        repo.write("tensile.toml", file);
        repo.add("tensile.toml");
        match wired_run(&repo.0, &args) {
            Err(SeamError::Problems(found)) => assert!(problems && !found.is_empty(), "{name}: {found:?}"),
            answer => assert_eq!(answer, Ok(RunOutcome::default()), "{name}"),
        }
        assert!(!repo.0.join(".tensile").exists(), "{name}");
    }
}

#[test]
fn wired_run_runs_an_adhoc_command_with_no_check_file() {
    let repo = Scratch::repo();
    let id = if cfg!(windows) { "cmd /C exit 0" } else { "sh -c exit 0" };
    let args = RunArgs { adhoc: Some(shell_words("exit 0", "exit 0")), ..RunArgs::default() };
    let outcome = wired_run(&repo.0, &args).unwrap();
    assert_eq!(outcome.reports.len(), 1);
    let report = &outcome.reports[0];
    assert_eq!((report.id.as_str(), report.kind.as_str(), report.local), (id, "command", true));
    assert_eq!(report.receipt_file, None);
    assert_eq!(outcome.counts.len(), 1);
    assert!(outcome.counts[0].ran);
    assert!(!repo.0.join("validation").exists());
}
