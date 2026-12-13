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

/// Build a library over an interface, its types and a pure helper.
fn chain(config: &str) -> Repo {
    let repo = Repo::cargo(&["suite"], config);
    for (name, dep) in [("suite", "interfaces"), ("interfaces", "types"), ("types", "math")] {
        repo.package(name, &format!("[dependencies]\n{dep}={{path='../{dep}'}}"));
        repo.write(&format!("{name}/src/lib.rs"), &format!("pub const N: u8 = {dep}::N;"));
    }
    repo.package("math", "");
    repo.write("math/src/lib.rs", "pub const N: u8 = 1;");
    Rust.add(&repo, "depth", "assert_eq!(suite::N, 1);", "");
    repo
}

fn feedback(repo: &Repo) -> String {
    repo.commit();
    let text = repo.text(&["prove", "--record"], 0);
    assert!(text.contains(&Rust.id("depth")) && text.contains("1 ran"), "{text}");
    text
}

const WARNING: &str = "code slop warning: test too deep.";

#[test]
fn above_max_depth_warns_with_the_longest_path() {
    let out = feedback(&chain("max_depth=2"));
    assert!(
        out.contains(WARNING) && out.contains("3 links") && out.contains("suite → interfaces → types → math"),
        "{out}"
    );
}

#[test]
fn library_at_max_depth_gets_no_warning() {
    let out = feedback(&chain("max_depth=3"));
    assert!(!out.contains(WARNING), "{out}");
}

#[test]
fn a_declared_program_gets_no_depth_warning() {
    let out = feedback(&chain("max_depth=2\nprograms=['suite']"));
    assert!(!out.contains(WARNING), "{out}");
}

#[test]
fn dev_dependency_cycle_has_a_finite_depth() {
    let repo = Repo::cargo(&["suite"], "max_depth=1");
    repo.package("suite", "[dev-dependencies]\nhelper={path='../helper'}");
    repo.package("helper", "[dependencies]\nsuite={path='../suite'}");
    repo.write("suite/src/lib.rs", "pub const N: u8 = 1;");
    repo.write("helper/src/lib.rs", "pub const N: u8 = suite::N;");
    Rust.add(&repo, "depth", "assert_eq!(helper::N, 1);", "");
    let out = feedback(&repo);
    assert!(
        out.contains(WARNING) && out.contains("2 links: suite → helper → suite"),
        "{out}"
    );
}
