use serde_json::{json, Value};

use super::publish_receipt::publish_receipt;
use super::scratch_repo::{Scratch, CHECK};

const OTHER: &str = "[[check]]\nid = \"other\"\nkind = \"command\"\nrun = \"git status\"\n";
const BAD: &str = "validation/jin/demo/0123456789abcdef.json";
const UNOWNED: &str = "validation/jin/unowned/0123456789abcdef.json";

fn fixture() -> Scratch {
    let repo = Scratch::repo();
    repo.write("jin.toml", &format!("{CHECK}\n{OTHER}"));
    repo.write("src/a.txt", "one\n");
    repo.commit("checks");
    publish_receipt(&repo.0, &format!("{CHECK}\n{OTHER}"), receipts::Verdict::Proven, &[]);
    publish_receipt(&repo.0, &format!("{OTHER}\n{CHECK}"), receipts::Verdict::Proven, &[]);
    repo.commit("proofs");
    let (code, out, err) = repo.run(&["status", "--json"]);
    assert_eq!(code, 0, "fixture must have two proven checks: {out} {err}");
    let report: Value = serde_json::from_str(&out).unwrap();
    for id in ["demo", "other"] {
        assert_eq!(check(&report, id)["verdict"], "proven", "{out}");
    }
    repo
}

fn check<'a>(report: &'a Value, id: &str) -> &'a Value {
    report["checks"].as_array().unwrap().iter().find(|check| check["id"] == id).unwrap()
}

fn refusal_case(case: &str) {
    let repo = fixture();
    let file = if case == "unowned" { UNOWNED } else { BAD };
    repo.write(file, "{}\n");
    if case == "proven" { repo.commit("not a receipt"); }
    let args: &[&str] = match case {
        "status" | "unowned" => &["status", "--json"],
        "proven" => &["proven", "HEAD", "--json"],
        "show_bad" => &["show", "demo"],
        "show_other" => &["show", "other"],
        "run" => &["run", "--json"],
        "checks" => &["checks"],
        _ => unreachable!(),
    };
    let snapshot = || {
        let mut files: Vec<_> = std::fs::read_dir(repo.0.join("validation/jin/demo")).unwrap()
            .map(|entry| {
                let entry = entry.unwrap();
                (entry.file_name(), std::fs::read(entry.path()).unwrap())
            }).collect();
        files.sort();
        files
    };
    let before = (case == "run").then(snapshot);
    let (code, out, err) = repo.run(args);
    let expected = match case {
        "status" | "proven" | "show_bad" => 6,
        "run" | "checks" => 2,
        _ => 0,
    };
    assert_eq!(code, expected, "{case}: {out} {err}");
    if matches!(case, "status" | "proven" | "unowned" | "run") {
        let report: Value = serde_json::from_str(&out).unwrap();
        assert_eq!(check(&report, "other")["verdict"], "proven", "{out}");
        if matches!(case, "status" | "proven") {
            assert_eq!(check(&report, "demo")["verdict"], "unproven", "{out}");
            assert!(check(&report, "demo")["reason"].as_str().unwrap().contains(file), "{out}");
            assert_eq!(report["problems"], json!([]), "{out}");
            let next = report["next"].as_str().unwrap();
            assert!(next.contains(file) && next.contains("remove") && next.contains("restore it from history"), "{out}");
        } else if case == "unowned" {
            assert_eq!(check(&report, "demo")["verdict"], "proven", "{out}");
            assert_eq!(report["problems"], json!([]), "{out}");
        } else {
            assert!(out.contains(file), "{out}");
            assert_eq!(std::fs::read_to_string(repo.0.join(file)).unwrap(), "{}\n");
            assert!(report["checks"].as_array().unwrap().iter().all(|check| check["id"] != "demo"), "{out}");
            assert_eq!(snapshot(), before.unwrap(), "demo receipt files changed");
        }
    } else if matches!(case, "show_bad" | "checks") {
        assert!(out.contains(file), "{out} {err}");
    } else {
        assert!(out.contains("proven"), "{out} {err}");
    }
}

macro_rules! refusal_cases {
    ($( $name:ident: $case:literal; )*) => { $(
        #[test]
        fn $name() { refusal_case($case); }
    )* };
}
refusal_cases! {
    status_not_a_receipt: "status";
    proven_not_a_receipt: "proven";
    show_not_a_receipt: "show_bad";
    show_other_check: "show_other";
    run_not_a_receipt: "run";
    checks_not_a_receipt: "checks";
    status_unowned_not_a_receipt: "unowned";
}
