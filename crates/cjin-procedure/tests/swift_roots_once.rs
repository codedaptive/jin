// codechi:test zit
mod stand_ins;
use stand_ins::{ran, Repo};

#[test]
fn changed_swift_files_in_one_target_are_listed_once_and_run() {
    let mut repo = Repo::new();
    repo.swift_roots = vec!["a".into()];
    let cases = [
        ("a/Tests/ShopTests/CartTests.swift", "sw:a/Tests/ShopTests/CartTests.swift::ShopTests.CartTests/testCart"),
        ("a/Tests/ShopTests/OrderTests.swift", "sw:a/Tests/ShopTests/OrderTests.swift::ShopTests.OrderTests/testOrder"),
        ("a/Tests/ShopTests/PayTests.swift", "sw:a/Tests/ShopTests/PayTests.swift::ShopTests.PayTests/testPay"),
    ];
    for (file, id) in cases {
        repo.states.insert(file.into(), "1".into());
        repo.declared.push((file.into(), "zut".into()));
        repo.outcomes.insert(id.into(), "pass".into());
        repo.inline.insert(id.into(), file.into());
    }
    repo.base = repo.states.clone();
    for (file, _) in cases {
        repo.edit(file, "2");
    }
    let (report, proved) = repo.prove("zut", Some("a"), false, false);
    proved.unwrap_or_else(|e| panic!("{e} {}", report.text()));
    for (_, id) in cases {
        assert!(ran(&report).contains(&id.to_string()), "{id}: {}", report.text());
    }
    let listed: Vec<String> = repo.listed.lock().unwrap().iter().filter(|entry| entry.starts_with("sw:")).cloned().collect();
    assert_eq!(listed, ["sw:a/Tests/ShopTests"]);
}
