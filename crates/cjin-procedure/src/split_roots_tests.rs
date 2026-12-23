// codechi:test zut
use crate::split_roots::split_roots;
use cjin_cases::RunnerConfig;
use std::collections::BTreeSet;

#[test]
fn keeps_runner_and_root_order_and_names_omitted_roots() {
    let runner = |name: &str, roots: &[&str]| RunnerConfig {
        name: name.into(), kind: "pytest".into(), roots: roots.iter().map(|r| (*r).into()).collect(), program: None,
    };
    let runners = [runner("z", &["one.py"]), runner("a", &["lib", "tests", "app"]), runner("b", &["tests"])];
    let set = |names: &[&str]| names.iter().map(|s| s.to_string()).collect::<BTreeSet<_>>();
    for (label, files, folders, expected, names) in [
        ("file", set(&["one.py"]), set(&[]),
            vec![("z", vec![]), ("a", vec!["lib", "tests", "app"]), ("b", vec!["tests"])], vec!["z:one.py"]),
        ("folder", set(&["tests/t.py"]), set(&["tests"]),
            vec![("z", vec!["one.py"]), ("a", vec!["lib", "app"]), ("b", vec![])], vec!["a:tests", "b:tests"]),
        ("partial folder", set(&["tests/t.py"]), set(&[]),
            vec![("z", vec!["one.py"]), ("a", vec!["lib", "tests", "app"]), ("b", vec!["tests"])], vec![]),
        ("present", set(&[]), set(&[]),
            vec![("z", vec!["one.py"]), ("a", vec!["lib", "tests", "app"]), ("b", vec!["tests"])], vec![]),
    ] {
        let (kept, omitted) = split_roots(&runners, &files, &folders);
        let actual: Vec<_> = kept.iter().map(|r| {
            (r.name.as_str(), r.roots.iter().map(|root| root.path.as_str()).collect::<Vec<_>>())
        }).collect();
        assert_eq!(actual, expected, "{label}");
        assert_eq!(omitted, names, "{label}");
    }
}
