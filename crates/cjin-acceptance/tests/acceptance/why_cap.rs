// codechi:test rit
use super::Python;

const FILES: usize = 2;
const PER_FILE: usize = 100;
const DATA: usize = 100;

fn data(n: usize) -> String {
    format!("suite/data/a_data_file_with_a_fairly_long_name_{n:03}.txt")
}

#[test]
fn a_large_change_keeps_each_why_to_ten_reasons_and_counts_the_rest() {
    let repo = Python.repo();
    let names: Vec<String> = (0..DATA).map(|n| format!("{:?}", data(n))).collect();
    repo.write("helper.py", &format!("NAMES = [{}]\n\ndef read_all():\n    return [open(n).read() for n in NAMES]\n", names.join(", ")));
    for n in 0..DATA {
        repo.write(&data(n), "one\n");
    }
    for file in 0..FILES {
        let body: String = (0..PER_FILE)
            .map(|t| format!("def test_{file:02}_{t:03}():\n    assert len(read_all()) == {DATA}\n\n"))
            .collect();
        repo.write(&format!("suite/test_reads_{file:02}.py"), &format!("from helper import read_all\n\n\n{body}"));
    }
    repo.record(FILES * PER_FILE);

    for n in 0..DATA {
        repo.write(&data(n), "two\n");
    }
    repo.git(&["add", "-A"]);
    let plan = repo.cjin(&["prove", "--plan"]).output().unwrap();
    let plan_text = String::from_utf8_lossy(&plan.stdout);
    assert_eq!(plan.status.code(), Some(0), "{plan_text}{}", String::from_utf8_lossy(&plan.stderr));
    let mut planned = std::collections::BTreeSet::new();
    for line in plan_text.lines().filter(|line| line.contains("suite/test_reads_")) {
        let (head, _) = line.split_once(", if it is a test of this level (").unwrap_or_else(|| panic!("{line}"));
        assert!(line.starts_with("would run "), "{line}");
        assert_eq!(line.matches("an earlier run read suite/data/a_data_file_with_a_fairly_long_name_").count(), 10, "{line}");
        assert!(line.ends_with(", and 90 more)"), "{line}");
        planned.insert(head.rsplit_once(": ").map_or(head, |(_, test)| test).to_string());
    }
    assert_eq!(planned.len(), FILES * PER_FILE, "{plan_text}");
    let out = repo.cjin(&["prove", "--json"]).output().unwrap();
    let text = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(0), "{text}{}", String::from_utf8_lossy(&out.stderr));
    assert!(out.stdout.len() < 1_000_000, "the json is {} bytes", out.stdout.len());
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap_or_else(|e| panic!("{e}: {text}"));
    let rows = report["tests"].as_array().unwrap_or_else(|| panic!("{text}"));
    assert_eq!(rows.len(), FILES * PER_FILE, "{text}");
    for row in rows {
        let why: Vec<&str> = row["why"].as_array().unwrap_or_else(|| panic!("{row}")).iter().map(|w| w.as_str().unwrap()).collect();
        assert_eq!(why.len(), 11, "{row}");
        assert_eq!(why[10], "and 90 more", "{row}");
        for reason in &why[..10] {
            assert!(reason.starts_with("an earlier run read suite/data/a_data_file_with_a_fairly_long_name_"), "{row}");
        }
    }
}
