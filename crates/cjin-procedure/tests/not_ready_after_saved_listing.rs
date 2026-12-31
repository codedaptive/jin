// codechi:test zit
mod stand_ins;

use cjin_store::Inventories;
use cjin_ting::{NotReady, TingError};
use stand_ins::Repo;
use std::time::Instant;

#[test]
fn genuine_stale_after_saved_listing_is_not_a_bound_stop() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.edit("a/src.py", "2");
    repo.bound_at_placement = true;
    repo.placement_error = Some(TingError::NotReady(NotReady::Stale("reindex recommended".into())));
    let (report, proved, result) = repo.prove_carried("zut", Some("a"), false, false);
    assert!(cjin_runner::deadline().is_some_and(|end| end <= Instant::now()));
    assert_eq!(*repo.listed.lock().unwrap(), ["py:a"]);
    assert_eq!(proved.listings_saved, 1);
    assert_eq!(proved.launched, 0);
    assert_eq!(repo.store.inventories_of("py:a").unwrap().len(), 1);
    let error = stand_ins::failed(result);
    assert!(error.starts_with("4:"), "{error}");
    assert!(error.contains("Ting not ready"), "{error}");
    assert!(error.contains("reindex recommended"), "{error}");
    assert!(!error.contains("the --within bound passed while Jin waited"), "{error}");
    assert!(!report.text().contains("the --within bound passed while Jin waited"), "{}", report.text());
    assert!(!error.contains("no-progress"), "{error}");
    assert!(!report.faults.iter().any(|fault| fault.reason == "no-progress"), "{}", report.text());
    assert!(report.stop_line.is_none(), "{}", report.text());
    assert!(report.ran.is_empty(), "{}", report.text());
}
