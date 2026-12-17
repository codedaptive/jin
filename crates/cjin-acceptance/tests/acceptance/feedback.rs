// codechi:test rit
use super::*;

fn broad(recommendations: bool) -> serde_json::Value {
    let config = if recommendations { "" } else { "recommendations=false" };
    let repo = Repo::cargo(&["suite"], config);
    let mut modules = String::new();
    for i in 0..20 {
        repo.write(&format!("suite/src/m{i}.rs"), "pub const N: usize = 1;");
        modules.push_str(&format!("pub mod m{i};\n"));
    }
    repo.write("suite/src/lib.rs", &modules);
    Rust.add(&repo, "broad", "assert_eq!(suite::m0::N, 1);", "");
    let report = repo.record(1);
    let finding = report["feedback"]
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f["kind"] == "broad")
        .unwrap_or_else(|| panic!("{report}"));
    assert_eq!(finding["tests"][0], Rust.id("broad"), "{report}");
    assert!(finding["nature"].as_str().unwrap().contains("suite"), "{report}");
    finding.clone()
}

#[test]
fn twenty_one_source_files_get_a_split_recommendation() {
    let finding = broad(true);
    assert!(
        finding["recommendation"].as_str().unwrap().contains("split suite"),
        "{finding}"
    );
}

#[test]
fn disabling_recommendations_keeps_the_broad_finding() {
    let finding = broad(false);
    assert_eq!(
        finding.get("recommendation"),
        Some(&serde_json::Value::Null),
        "{finding}"
    );
}
