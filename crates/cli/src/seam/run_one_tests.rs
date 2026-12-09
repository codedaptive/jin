use super::outside_reads::OutsideReads;
use super::run_one::run_one;
use crate::args::RunArgs;
use crate::integration::scratch_repo::Scratch;
use crate::integration::shell_words::shell_words;
use crate::record::adhoc_check;
use crate::report::Verdict;
use checks::{Check, CheckIndex};

fn passing_check() -> Check {
    Check { id: "demo".into(), ..adhoc_check(&shell_words("exit 0", "exit 0")) }
}

#[test]
fn run_one_answers_from_the_directory_and_runs_otherwise() {
    let repo = Scratch::repo();
    repo.write("a.txt", "one\n");
    let check = passing_check();
    let mut store = receipts::open_store(&repo.0).unwrap();
    let fresh = RunArgs { fresh: true, ..RunArgs::default() };
    let sealed = RunArgs { sealed: true, ..RunArgs::default() };
    // Each step in order: its name, its options, whether it is local, then whether a receipt answered and whether
    // the receipt went into validation/jin/.
    let steps: Vec<(&str, RunArgs, bool, bool, bool)> = vec![
        ("the first run runs and shares its receipt", RunArgs::default(), false, false, true),
        ("nothing changed: the directory's receipt answers", RunArgs::default(), false, true, false),
        ("--sealed is never answered by a receipt of a run that was not sealed", sealed.clone(), false, false, true),
        ("--sealed is answered by a sealed run's receipt", sealed, false, true, false),
        ("--fresh runs where a receipt answers", fresh.clone(), false, false, true),
        ("a local run keeps its receipt in the store", fresh, true, false, false),
        ("the store answers a local run", RunArgs::default(), true, true, false),
        ("a local run's receipt is never written back: the declared check runs", RunArgs::default(), false, false, true),
    ];
    for (name, args, local, answered, shared) in steps {
        let (report, count) = run_one(&check, &CheckIndex::new(&[]), &repo.0, &mut store, &args, local, None, &mut OutsideReads::default());
        assert_eq!(report.verdict, Verdict::Receipt(receipts::Verdict::Proven), "{name}: {report:?}");
        assert_eq!(report.answered, answered, "{name}");
        assert_eq!(report.local, local, "{name}");
        let count = count.unwrap_or_else(|| panic!("{name}: no count"));
        assert_eq!((count.check.as_str(), count.ran), ("demo", !answered), "{name}");
        let receipt = report.receipt.clone().unwrap_or_else(|| panic!("{name}: no receipt"));
        let file = shared.then(|| format!("validation/jin/demo/{receipt}.json"));
        assert_eq!(report.receipt_file, file, "{name}");
        assert_eq!(repo.0.join(format!("validation/jin/demo/{receipt}.json")).is_file(), !local, "{name}");
    }
}

#[test]
fn run_one_failed_with_no_failing_tests_on_record_runs_nothing() {
    let repo = Scratch::repo();
    repo.write("a.txt", "one\n");
    let mut store = receipts::open_store(&repo.0).unwrap();
    let failed = RunArgs { failed: true, ..RunArgs::default() };
    for name in ["no receipt at all", "a receipt with no failing test"] {
        let (report, count) = run_one(&passing_check(), &CheckIndex::new(&[]), &repo.0, &mut store, &failed, false, None, &mut OutsideReads::default());
        assert_eq!(report.verdict, Verdict::Unproven, "{name}");
        assert_eq!(report.reason.as_deref(), Some("no failing tests on record: ccjin run demo"), "{name}");
        assert_eq!(count, None, "{name}");
        run_one(&passing_check(), &CheckIndex::new(&[]), &repo.0, &mut store, &RunArgs::default(), false, None, &mut OutsideReads::default());
    }
    // The one whole run's receipt; neither --failed call kept one.
    let receipts = std::fs::read_dir(repo.0.join(".jin/receipts/demo")).unwrap();
    let kept = receipts.filter(|entry| entry.as_ref().unwrap().path().extension().is_some_and(|e| e == "json"));
    assert_eq!(kept.count(), 1);
}
