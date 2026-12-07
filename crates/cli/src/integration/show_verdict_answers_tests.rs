use super::publish_receipt::publish_receipt;
use super::scratch_repo::{Scratch, CHECK};
use crate::args::ShowArgs;
use crate::seam::{Proving, Wired};
use receipts::Verdict;

#[test]
fn wired_show_by_check_names_the_newest_own_receipt_whatever_its_verdict() {
    for (verdict, code) in [(Verdict::Proven, 0), (Verdict::Broken, 5), (Verdict::Hung, 5), (Verdict::NoTests, 4)] {
        let repo = Scratch::repo();
        repo.write("jin.toml", CHECK);
        repo.write("src/a.txt", "one\n");
        repo.add("jin.toml");
        repo.add("src/a.txt");
        let id = publish_receipt(&repo.0, CHECK, verdict, &[]);
        let args = ShowArgs { target: "demo".into(), log: false, json: false, tests: false, anywhere: false };
        let found = Wired.show(&repo.0, &args).unwrap();
        assert_eq!(found.as_ref().map(|s| s.receipt.outcome.verdict), Some(verdict), "{verdict:?}");
        assert_eq!(found.as_ref().map(|s| s.receipt.id.as_str()), Some(id.as_str()), "{verdict:?}");
        assert_eq!(found.as_ref().map(|s| s.not_answering), Some(verdict != Verdict::Proven), "{verdict:?}");
        let id_args = ShowArgs { target: id, ..args.clone() };
        assert_eq!(crate::verbs::verb_show(&id_args, &Wired, &repo.0).code, code, "by id: {verdict:?}");
        assert_eq!(crate::verbs::verb_show(&args, &Wired, &repo.0).code, code, "by check: {verdict:?}");
    }
}
