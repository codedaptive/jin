// codechi:test zit
mod stand_ins;

use stand_ins::Repo;

#[test]
fn bound_after_saved_listing_names_zero_started_once() {
    let mut repo = Repo::new();
    repo.cargo_roots.clear();
    repo.listing_rows = true;
    repo.edit("a/src.py", "2");
    repo.edit("b/src.py", "2");
    repo.bounded_listings.push("py:b".into());
    let (report, proved, result) = repo.prove_carried("zut", None, false, true);
    let text = report.text();
    assert!(result.is_ok(), "{result:?}: {text}");
    assert_eq!(proved.listings_saved, 1, "{text}");
    assert_eq!(proved.launched, 0, "{text}");
    assert_eq!(report.exit, 5, "{text}");
    let line = text.lines().find(|line| line.starts_with("the bound passed"))
        .unwrap_or_else(|| panic!("{text}"));
    assert!(line.contains("; 0 test runs started"), "{line}");
    assert_eq!(text.matches("0 test runs started").count(), 1, "{text}");
}
