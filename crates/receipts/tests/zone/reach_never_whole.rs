use receipts::{
    answer_on_platform, current_platform, key_of, newest_counting, open_store, proof_at_commit,
    seal_receipt, seal_receipt_built, test_list_text, CheckRules, RunScope, Verdict,
};
use tempfile::tempdir;

use crate::git_support::{check, commit, init, key, matching, write, CHECK};
use crate::support::receipt;

fn rebuilt_store(selection: &str, answers: bool) {
    let dir = tempdir().unwrap();
    let (sealed, _, names) = receipt(RunScope::Whole, "linux-x86_64", 100, Verdict::Proven);
    let mut changed = sealed.receipt.clone();
    changed.selection = selection.into();
    let sealed = seal_receipt(changed);
    let key = key_of(&sealed.receipt);
    write(dir.path(), &format!("validation/tensile/unit/{}.json", sealed.receipt.id), &sealed.text);
    write(dir.path(), &format!("validation/tensile/unit/tests-{}.txt", sealed.receipt.tests.list), &test_list_text(&names));

    let store = open_store(dir.path()).unwrap();
    let candidates = store.receipts("unit");
    let rules = CheckRules::default();
    assert_eq!(
        (
            answer_on_platform(&candidates, &key, &rules, &current_platform()).answer.is_some(),
            newest_counting(&candidates, &key, &rules).is_some(),
        ),
        (answers, answers),
        "selection {selection}"
    );
}

fn committed_proof(selection: &str, answers: bool) {
    let dir = tempdir().unwrap();
    init(dir.path());
    let check = check(CHECK);
    let key = key(dir.path(), &check);
    let (sealed, names) = matching(&key, &check, 100);
    let mut changed = sealed.receipt.clone();
    changed.selection = selection.into();
    let sealed = seal_receipt_built(changed, "build-one");
    write(dir.path(), &format!("validation/tensile/unit/{}.json", sealed.receipt.id), &sealed.text);
    write(dir.path(), &format!("validation/tensile/unit/tests-{}.txt", sealed.receipt.tests.list), &test_list_text(&names));
    commit(dir.path(), "receipt");

    let proof = proof_at_commit(dir.path(), "HEAD", &|_| vec![]).unwrap();
    assert_eq!(proof.checks.len(), 1);
    assert_eq!(proof.checks[0].receipt.is_some(), answers, "selection {selection}");
}

macro_rules! row {
    ($name:ident, $setup:ident, $selection:literal, $answers:literal) => {
        #[test]
        fn $name() {
            $setup($selection, $answers);
        }
    };
}

row!(rebuilt_store_all, rebuilt_store, "all", true);
row!(rebuilt_store_reach, rebuilt_store, "reach", false);
row!(committed_proof_all, committed_proof, "all", true);
row!(committed_proof_reach, committed_proof, "reach", false);
