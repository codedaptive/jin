use crate::{read_checks, Check, CheckFile, Cover, Problem};

fn file(path: &str, text: &str) -> CheckFile {
    CheckFile { path: path.to_string(), text: text.to_string() }
}

fn ids(checks: &[Check]) -> Vec<(&str, &str)> {
    checks.iter().map(|c| (c.file.as_str(), c.id.as_str())).collect()
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

const ONE: &str = "[[check]]\nid = \"a\"\nrun = \"cargo test\"\n";

#[test]
fn an_id_used_in_two_files_is_one_problem_naming_both_places_and_the_second_is_dropped() {
    let got = read_checks(&[file("tensile.toml", ONE), file("crates/x/tensile.toml", ONE)], &|_| false);
    let expected = Problem {
        file: "crates/x/tensile.toml".to_string(),
        line: 2,
        col: 6,
        what: "the id `a` is used twice: here and at tensile.toml:2:6".to_string(),
        fix: "give each check its own id".to_string(),
    };
    assert_eq!(ids(&got.checks), vec![("tensile.toml", "a")]);
    assert_eq!(got.problems, vec![expected.clone()]);
    assert_eq!(
        expected.to_string(),
        "crates/x/tensile.toml:2:6  the id `a` is used twice: here and at tensile.toml:2:6  give each check its own id"
    );
}

#[test]
fn an_id_used_twice_in_one_file_keeps_the_first() {
    let text = "[[check]]\nid = \"a\"\nrun = \"cargo test\"\n[[check]]\nid = \"a\"\nrun = \"cargo nextest run\"\n";
    let got = read_checks(&[file("tensile.toml", text)], &|_| false);
    assert_eq!(got.checks.iter().map(|c| c.run.clone()).collect::<Vec<_>>(), vec![strings(&["cargo", "test"])]);
    let places: Vec<(usize, usize, &str)> =
        got.problems.iter().map(|p| (p.line, p.col, p.what.as_str())).collect();
    assert_eq!(places, vec![(5, 6, "the id `a` is used twice: here and at tensile.toml:2:6")]);
}

#[test]
fn a_check_dropped_for_a_problem_does_not_claim_its_id() {
    let text = "[[check]]\nid = \"a\"\nrun = \"cargo test\"\nkind = \"x\"\n[[check]]\nid = \"a\"\nrun = \"cargo test\"\n";
    let got = read_checks(&[file("tensile.toml", text)], &|_| false);
    assert_eq!(got.checks.iter().map(|c| c.line).collect::<Vec<_>>(), vec![6]);
    assert_eq!(got.problems.iter().map(|p| p.what.as_str()).collect::<Vec<_>>(), vec!["unknown kind `x`"]);
}

#[test]
fn checks_keep_file_order_and_problems_are_sorted_by_file_line_and_column() {
    let z = "[[check]]\nid = \"z\"\nrun = \"cargo test\"\n[[check]]\nid = \"q\"\nzzz = 1\nkind = \"bad\"\n";
    let a = "x = 1\n[[check]]\nid = \"a\"\nrun = \"cargo test\"\n";
    let got = read_checks(&[file("z/tensile.toml", z), file("a/tensile.toml", a)], &|_| false);
    assert_eq!(ids(&got.checks), vec![("z/tensile.toml", "z"), ("a/tensile.toml", "a")]);
    let places: Vec<(&str, usize, usize, &str)> =
        got.problems.iter().map(|p| (p.file.as_str(), p.line, p.col, p.what.as_str())).collect();
    let expected = vec![
        ("a/tensile.toml", 1, 1, "unknown field `x`"),
        ("z/tensile.toml", 4, 1, "the check has no run"),
        ("z/tensile.toml", 6, 1, "unknown field `zzz`"),
        ("z/tensile.toml", 7, 8, "unknown kind `bad`"),
    ];
    assert_eq!(places, expected);
}

#[test]
fn a_nested_file_resolves_its_paths_repository_relative() {
    let text = "[[check]]\n\
        id = \"x-unit\"\n\
        run = \"./test.sh\"\n\
        kind = \"command\"\n\
        covers = [\"src/\"]\n\
        also = [\"../../fixtures/q/\"]\n\
        outside = [\"../../../sib\"]\n\
        ignore = [\"gen/out.txt\"]\n\
        results = \"out/r.xml\"\n";
    let in_repo = |p: &str| p == "crates/x/test.sh";
    let got = read_checks(&[file("crates/x/tensile.toml", text)], &in_repo);
    assert_eq!(got.problems, Vec::new());
    let check = &got.checks[0];
    assert_eq!(check.cover, Cover::Paths(strings(&["crates/x/src"])));
    assert_eq!(check.also, strings(&["fixtures/q"]));
    assert_eq!(check.outside, strings(&["../sib"]));
    assert_eq!(check.ignore, strings(&["crates/x/gen/out.txt"]));
    assert_eq!(check.results, Some("crates/x/out/r.xml".to_string()));
    assert_eq!(check.starts, Some("crates/x/test.sh".to_string()));
    assert_eq!(check.run, strings(&["./test.sh"]));
}

#[test]
fn no_files_give_nothing() {
    let got = read_checks(&[], &|_| true);
    assert_eq!((got.checks, got.problems), (Vec::new(), Vec::new()));
}

#[test]
fn ids_differing_only_in_case_in_two_files_are_one_problem_and_the_second_is_dropped() {
    let upper = "[[check]]\nid = \"Unit\"\nrun = \"cargo test\"\n";
    let lower = "[[check]]\nid = \"unit\"\nrun = \"cargo test\"\n";
    let got = read_checks(&[file("tensile.toml", upper), file("crates/x/tensile.toml", lower)], &|_| false);
    let expected = Problem {
        file: "crates/x/tensile.toml".to_string(),
        line: 2,
        col: 6,
        what: "the id `unit` is used twice: here and at tensile.toml:2:6".to_string(),
        fix: "give each check its own id".to_string(),
    };
    assert_eq!(ids(&got.checks), vec![("tensile.toml", "Unit")]);
    assert_eq!(got.problems, vec![expected]);
}

#[test]
fn ids_differing_only_in_case_in_one_file_keep_the_first() {
    let text = "[[check]]\nid = \"unit\"\nrun = \"cargo test\"\n[[check]]\nid = \"UNIT\"\nrun = \"cargo test\"\n";
    let got = read_checks(&[file("tensile.toml", text)], &|_| false);
    assert_eq!(ids(&got.checks), vec![("tensile.toml", "unit")]);
    let places: Vec<(usize, usize, &str)> =
        got.problems.iter().map(|p| (p.line, p.col, p.what.as_str())).collect();
    assert_eq!(places, vec![(5, 6, "the id `UNIT` is used twice: here and at tensile.toml:2:6")]);
}

#[test]
fn distinct_ids_are_both_kept() {
    let text = "[[check]]\nid = \"unit\"\nrun = \"cargo test\"\n[[check]]\nid = \"unit-x\"\nrun = \"cargo test\"\n";
    let got = read_checks(&[file("tensile.toml", text)], &|_| false);
    assert_eq!(ids(&got.checks), vec![("tensile.toml", "unit"), ("tensile.toml", "unit-x")]);
    assert_eq!(got.problems, Vec::new());
}
