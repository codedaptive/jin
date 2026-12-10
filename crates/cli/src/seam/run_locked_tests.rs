use super::outside_reads::OutsideReads;
use super::run_locked::run_locked;
use super::run_plan::RunPlan;
use crate::integration::scratch_repo::Scratch;
use crate::integration::shell_words::shell_words;
use crate::record::adhoc_check;
use checks::{Check, CheckIndex};
use receipts::{check_definition_hash_with_index, make_key, DefinitionHash, Narrowing, RunAnswer, RunScope};

/// A row: its name, the names asked for, the run's scope, the names expected not to run, and whether it is shared.
type Row = (&'static str, Vec<String>, RunScope, Vec<String>, bool);

#[test]
fn run_locked_names_the_tests_asked_for_that_did_not_run() {
    let repo = Scratch::repo();
    repo.write("a.txt", "one\n");
    // A command check runs whole and reads no tests, so no name asked for runs.
    let check = Check { id: "demo".into(), ..adhoc_check(&shell_words("exit 0", "exit 0")) };
    let covered = runners::cover::read_covered_code(&check, &repo.0).unwrap();
    let index = CheckIndex::new(&[]);
    let key = make_key(&covered.hash, DefinitionHash::Hex(&check_definition_hash_with_index(&check, &index))).unwrap();
    let mut store = receipts::open_store(&repo.0).unwrap();
    let rows: Vec<Row> = vec![
        ("a whole run asks for no names", Vec::new(), RunScope::Whole, Vec::new(), true),
        ("--failed names a command check cannot run", vec!["t_b".into()], RunScope::Failed, vec!["t_b".into()], false),
    ];
    for (name, names, scope, unrun, shared) in rows {
        let plan = RunPlan {
            check: &check,
            index: &index,
            top: &repo.0,
            covered: covered.clone(),
            package: None,
            names,
            scope,
            sealed: false,
            last_list: None,
            settles: Vec::new(),
            live: false,
            narrowing: &Narrowing::default(),
        };
        let (answer, found, _) = run_locked(&mut store, &key, plan, &mut OutsideReads::default());
        assert_eq!(found, unrun, "{name}");
        match answer {
            Ok(RunAnswer::Ran { receipt, published }) => {
                assert_eq!(receipt.outcome.verdict, receipts::Verdict::Proven, "{name}");
                assert_eq!(published.shared, shared, "{name}");
            }
            other => panic!("{name}: {other:?}"),
        }
    }
}
