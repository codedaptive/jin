// codechi:test zit
mod stand_ins;

use cjin_store::{Observations, Receipts, Recorded};
use stand_ins::{id, ran, Repo};
use store_memory::Damage;

#[test]
fn quiet_zone_with_unstored_result_is_visited() {
    for name in ["stored", "unstored", "damaged"] {
        if !stand_ins::told_row_in_child("quiet_zone_with_unstored_result_is_visited", name) {
            continue;
        }
        let mut repo = Repo::new();
        repo.edit("a/src.py", "2");
        let test = id("a/test_one.py");
        let (first, proved) = repo.prove("zut", Some("a"), false, false);
        proved.unwrap();
        assert!(ran(&first).contains(&test), "{}", first.text());
        let mut receipt = repo.store.latest_receipt("zone:a", "zut").unwrap().unwrap();
        let held = receipt.tests.iter_mut().find(|held| held.test == test).unwrap();
        if name == "unstored" {
            held.result = "gone-result".into();
            repo.save_receipt_now(&receipt);
            assert_eq!(repo.store.latest_receipt("zone:a", "zut").unwrap(), Some(receipt));
            let observations = repo.store.observations_of(std::slice::from_ref(&test)).unwrap();
            assert!(!observations.values().flatten().any(|record| match record {
                Recorded::Read(read) => read.id == "gone-result",
                Recorded::Damaged(damaged) => damaged.id == "gone-result",
            }));
        } else if name == "damaged" {
            assert!(repo.store.lose(Damage::Unreadable { id: held.result.clone(), reason: "bad record".into() }).unwrap());
        }
        repo.base = repo.states.clone();
        let (report, proved) = repo.prove("zut", Some("a"), false, false);
        let finding = "1 zones with no changed file hold a receipt resting on a result that is no longer stored; they are visited.";
        if name == "damaged" {
            assert!(!report.findings.iter().any(|line| line == finding), "{}", report.text());
        } else if name == "unstored" {
            proved.unwrap();
            assert!(report.findings.iter().any(|line| line == finding), "{}", report.text());
            let ending = format!("the result it holds for {test} is no longer stored.");
            assert!(report.findings.iter().any(|line| {
                line.starts_with("zone:a zut: receipt ") && line.contains("no longer holds") && line.ends_with(&ending)
            }), "{}", report.text());
            let picked = ran(&report).contains(&test) || report.answered.iter().any(|(case, answer)| case.id == test && answer.result_id != "gone-result");
            assert!(picked, "{}", report.text());
        } else {
            proved.unwrap();
            assert!(!report.findings.iter().any(|line| line == finding), "{}", report.text());
            assert!(!ran(&report).contains(&test), "{}", report.text());
            assert!(report.findings.iter().any(|line| line == "1 zones have no changed file and were not visited."), "{}", report.text());
        }
    }
}
