use super::publish_receipt::publish_receipt;
use super::scratch_repo::{Scratch, CHECK};
use crate::args::ShowArgs;
use crate::seam::{Proving, Wired};
use receipts::Verdict;

#[test]
fn wired_show_by_check_shows_only_a_receipt_whose_verdict_answers() {
    // verdict of this machine's newest receipt on the current code, shown
    for (verdict, shown) in [(Verdict::Proven, true), (Verdict::Broken, false), (Verdict::Hung, false), (Verdict::NoTests, false)] {
        let repo = Scratch::repo();
        repo.write("jin.toml", CHECK);
        repo.write("src/a.txt", "one\n");
        repo.add("jin.toml");
        repo.add("src/a.txt");
        publish_receipt(&repo.0, CHECK, verdict, &[]);
        let args = ShowArgs { target: "demo".into(), log: false, json: false, tests: false, anywhere: false };
        let found = Wired.show(&repo.0, &args).unwrap();
        assert_eq!(found.as_ref().map(|s| s.receipt.outcome.verdict), shown.then_some(verdict), "{verdict:?}");
    }
}
