// codechi:test zit
mod stand_ins;
use cjin_store::Receipts;
use stand_ins::{id, ran, Repo};

fn unkept_result(unkept: &[String]) {
    let test = id("a/test_two.py");
    let mut repo = Repo::new();
    repo.unkept = unkept.to_vec();
    let (first, proved) = repo.prove("zit", Some("a"), false, true);
    assert!(proved.is_ok(), "first: {proved:?}; {}", first.text());
    assert_eq!(first.exit, 0, "{}", first.text());
    assert!(ran(&first).contains(&test), "{}", first.text());
    assert!(!first.text().contains("tool fault"), "{}", first.text());
    assert_eq!(repo.store.latest_receipt("zone:a", "zit").unwrap().is_some(), unkept.is_empty(), "{}", first.text());

    let (second, proved) = repo.prove("zit", Some("a"), false, true);
    assert!(proved.is_ok(), "second: {proved:?}; {}", second.text());
    assert_eq!(second.exit, 0, "{}", second.text());
    assert!(!second.text().contains("tool fault"), "{}", second.text());
    assert_eq!(ran(&second).contains(&test), !unkept.is_empty(), "{}", second.text());
    assert_eq!(repo.store.latest_receipt("zone:a", "zit").unwrap().is_some(), unkept.is_empty(), "{}", second.text());
}

macro_rules! unkept_result_rows {
    ($($name:ident: $unkept:expr),+ $(,)?) => {
        $(#[test] fn $name() { unkept_result($unkept); })+
    };
}

unkept_result_rows! {
    unkept_result_runs_again: &[id("a/test_two.py")],
    kept_result_is_reused: &[],
}
