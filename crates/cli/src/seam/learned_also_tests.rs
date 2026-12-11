use super::learned_also::learned_also;
use procio::{RunReport, Unseen, UnseenWhy};
use receipts::Verdict as R;
use runners::{CheckRun, LearnRun};
use std::time::Duration;

// (case, learning run, its second run compiled again, expected also, expected notes)
type Row<'a> = (&'a str, LearnRun, bool, Vec<&'a str>, Vec<&'a str>);

fn learned(verdict: R, reason: &str, started: bool) -> LearnRun {
    LearnRun {
        run: CheckRun {
            outcome: receipts::Outcome { verdict, reason: reason.into(), exit_code: None },
            report: started.then_some(RunReport { outcome: procio::Outcome::Exited { code: 0 }, wall: Duration::from_millis(2600), cpu: None }),
            ..CheckRun::default()
        },
        left_out: vec![], ignored: vec![], unseen: vec![], read_error: None,
    }
}

#[test]
fn learned_also_writes_what_the_learning_run_showed() {
    let left_out: Vec<String> = vec!["data/a".into(), "data/st*r/b".into(), ".jin/x".into(), "sub/jin.toml".into(), "lib/c".into()];
    let with_left_out = |mut run: LearnRun| {
        run.left_out = left_out.clone();
        run
    };
    let mut unseen = with_left_out(learned(R::Proven, "", true));
    unseen.unseen.push(Unseen { program: "/opt/tool".into(), why: UnseenWhy::Protected });
    unseen.read_error = Some("sort failed".into());
    let cc = || {
        let mut run = learned(R::Proven, "", true);
        run.unseen.push(Unseen { program: "/usr/bin/cc".into(), why: UnseenWhy::Protected });
        run
    };
    let mut unsorted = learned(R::Proven, "", true);
    unsorted.read_error = Some("sort failed".into());
    let rows: [Row; 12] = [
        ("not available", with_left_out(learned(R::NotAvailable, "pytest", true)), false, vec![], vec!["check unit is written as drafted: pytest is not installed, so its learning run did not start"]),
        ("not started", with_left_out(learned(R::Proven, "", false)), false, vec![], vec!["check unit is written as drafted: its learning run did not start"]),
        ("hung", with_left_out(learned(R::Hung, "no output for 60s", true)), false, vec![], vec!["check unit is written as drafted: its learning run hung: no output for 60s"]),
        ("hung bare", learned(R::Hung, "", true), false, vec![], vec!["check unit is written as drafted: its learning run hung"]),
        ("broken", learned(R::Broken, "exit 2", true), false, vec![], vec!["check unit is written as drafted: its learning run broke: exit 2"]),
        ("broken bare", learned(R::Broken, "", true), false, vec![], vec!["check unit is written as drafted: its learning run broke"]),
        ("unseen and unsorted", unseen, false, vec![], vec![
            "check unit is written as drafted: /opt/tool was not watched, so what it read was not seen: make the learning run on Linux",
            "check unit is written as drafted: its reads cannot be sorted: sort failed",
        ]),
        ("protected", cc(), false, vec![], vec![
            "check unit is written as drafted: /usr/bin/cc was not watched, so what it read was not seen: start the tool by a path outside /usr/bin, /bin, /sbin and /System, or make the learning run on Linux",
        ]),
        ("protected rebuilt", cc(), true, vec![], vec![
            "check unit is written as drafted: /usr/bin/cc was not watched, so what it read was not seen: make the learning run on Linux",
        ]),
        ("unsorted", unsorted, false, vec![], vec!["check unit is written as drafted: its reads cannot be sorted: sort failed"]),
        ("proven", with_left_out(learned(R::Proven, "", true)), false, vec!["data/a", "lib/c"], vec![
            "check unit read data/st*r/b, which its cover leaves out; also cannot hold a path with * or ?: add \"data\" to also",
        ]),
        ("failed", with_left_out(learned(R::Failed, "tests failed", true)), false, vec!["data/a", "lib/c"], vec![
            "check unit read data/st*r/b, which its cover leaves out; also cannot hold a path with * or ?: add \"data\" to also",
        ]),
    ];
    for (name, run, rebuilt, also, notes) in rows {
        let (got_also, got_notes) = learned_also("unit", &run, rebuilt);
        assert_eq!(got_also, also, "{name}: also");
        assert_eq!(got_notes, notes, "{name}: notes");
    }
}
