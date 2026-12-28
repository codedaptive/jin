// codechi:test zit
use super::untraced;
use crate::{CleanRun, Cmd, Outcome, RunSpec};

#[test]
fn missing_program_names_no_tracer_fault() {
    let folder = std::env::temp_dir().join(format!("cj-untraced-{}", std::process::id()));
    std::fs::create_dir(&folder).unwrap();
    let spec = RunSpec::new(Cmd::new(folder.join("cj-no-such-program")), folder.join("log"));
    let run = untraced(&spec, &CleanRun::default(), Some("could not make the trace folder: x".into())).run;
    std::fs::remove_dir_all(folder).unwrap();

    assert_eq!(run.report.outcome, Outcome::NotInstalled);
    assert!(run.unseen.is_empty(), "{:?}", run.unseen);
}
