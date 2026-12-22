// codechi:test zit
mod stand_ins;
use cjin_store::History;
use stand_ins::Repo;

#[test]
fn failed_untraced_listings_are_not_kept() {
    let mut failures = Vec::new();
    for (name, source) in [("swift failed", "sw:a"), ("tracer fault", "py:a")] {
        let result = std::panic::catch_unwind(|| {
            let mut repo = Repo::new();
            if source == "sw:a" {
                repo.swift_roots = vec!["a".into()];
                for file in ["a/Tests/ShopTests/CartTests.swift", "a/Sources/Cart.swift"] {
                    for map in [&mut repo.states, &mut repo.base] {
                        map.insert(file.into(), "1".into());
                    }
                }
                repo.declared.push(("a/Tests/ShopTests/CartTests.swift".into(), "zut".into()));
                let test = "sw:a/Tests/ShopTests/::ShopTests.CartTests/testTotal".to_string();
                repo.outcomes.insert(test.clone(), "pass".into());
                repo.inline.insert(test.clone(), "a/Tests/ShopTests/".into());
                repo.compiled.insert(test, vec!["a/Sources/Cart.swift".into()]);
                repo.failing.push(source.into());
                repo.edit("a/Tests/ShopTests/CartTests.swift", "2");
            } else {
                repo.untraced_once.push(source.into());
                repo.edit("a/src.py", "2");
            }
            let (proof, _) = repo.prove("zut", Some("a"), false, source == "sw:a");
            assert!(repo.listed.lock().unwrap().iter().any(|listed| listed == source),
                "{name}: {source} was not listed in the proof: {}", proof.text());
            let (plan, _) = repo.prove("zut", Some("a"), true, source == "sw:a");
            let forbidden = format!("the last listing of {source} failed");
            assert!(!plan.findings.iter().any(|finding| finding.contains(&forbidden)),
                "{name}: plan retained {forbidden}: {}", plan.text());
            let notes = repo.store.findings().unwrap();
            assert!(!notes.iter().any(|(kind, note)| kind == cjin_procedure::LISTING && note.starts_with(&format!("{source}\t"))),
                "{name}: a listing note for {source} was kept: {notes:?}");
        });
        if result.is_err() {
            failures.push(name);
        }
    }
    assert!(failures.is_empty(), "failed rows: {failures:?}");
}
