//! Tests of `definition_with_numbers`: expected bytes are written out by hand from the format in its doc comment.

use std::collections::BTreeMap;

use crate::definition_with_numbers::definition_with_numbers_tests::test_base;
use crate::{definition_with_numbers, Check, Cover, Kind};

pub(crate) fn words(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

fn env(pairs: &[(&str, &str)]) -> BTreeMap<String, String> {
    pairs.iter().map(|(key, value)| (key.to_string(), value.to_string())).collect()
}

/// One edit made to the kind-test base check.
pub(crate) type Edit = Box<dyn Fn(&mut Check)>;

pub(crate) fn changed(edit: impl FnOnce(&mut Check)) -> Vec<u8> {
    let mut check = test_base();
    edit(&mut check);
    definition_with_numbers(&check, &[])
}

pub(crate) const TEST_BASE: &str = "tensile-check-definition 2\nkind test\nrunner -\nlevel -\nrun 2 5:cargo 4:test\n\
cover repository\nstarts -\nalso 0\nenv 0\n";

#[test]
fn every_part_present_is_the_whole_literal() {
    let mut check = test_base();
    check.kind = Kind::Command;
    check.runner = Some("junit".to_string());
    check.level = Some("unit".to_string());
    check.run = words(&["make", "check", "DIR=src"]);
    check.cover = Cover::Paths(words(&["src", "lib", "src"]));
    check.starts = Some("scripts/t.sh".to_string());
    check.also = words(&["tests/fx", "data"]);
    check.env = env(&[("RUST_LOG", "debug"), ("CI", "1")]);
    let expected = "tensile-check-definition 2\nkind command\nrunner 5:junit\nlevel 4:unit\n\
run 3 4:make 5:check 7:DIR=src\ncover paths 2 3:lib 3:src\nstarts 12:scripts/t.sh\n\
also 2 4:data 8:tests/fx\nenv 2 2:CI 1:1 8:RUST_LOG 5:debug\n";
    assert_eq!(String::from_utf8(definition_with_numbers(&check, &[])).unwrap(), expected);
}

#[test]
fn each_package_cover_and_empty_run_has_its_line() {
    let cases: [(Edit, &str); 3] = [
        (Box::new(|c| c.cover = Cover::Package(Some("ccjin".to_string()))), "\ncover package 5:ccjin\n"),
        (Box::new(|c| c.cover = Cover::Package(None)), "\ncover package -\n"),
        (Box::new(|c| c.run = Vec::new()), "\nrun 0\n"),
    ];
    for (edit, line) in cases {
        let text = String::from_utf8(changed(edit)).unwrap();
        assert!(text.contains(line), "{line:?} missing from {text:?}");
    }
}

#[test]
fn each_part_in_the_definition_changes_the_bytes() {
    let edits: Vec<(&str, Edit)> = vec![
        ("one command word", Box::new(|c| c.run = words(&["cargo", "build"]))),
        ("runner", Box::new(|c| c.runner = Some("tap".to_string()))),
        ("kind", Box::new(|c| c.kind = Kind::Command)),
        ("level", Box::new(|c| c.level = Some("integration".to_string()))),
        ("cover paths", Box::new(|c| c.cover = Cover::Paths(words(&["src"])))),
        ("cover package", Box::new(|c| c.cover = Cover::Package(None))),
        ("starts", Box::new(|c| c.starts = Some("run.sh".to_string()))),
        ("also", Box::new(|c| c.also = words(&["fixtures"]))),
        ("env key added", Box::new(|c| c.env = env(&[("CI", "1")]))),
    ];
    for (part, edit) in edits {
        assert_ne!(changed(edit), TEST_BASE.as_bytes(), "{part} did not change the definition");
    }
}

#[test]
fn package_named_and_unnamed_differ_and_paths_differ_from_package() {
    let named = changed(|c| c.cover = Cover::Package(Some("ccjin".to_string())));
    let unnamed = changed(|c| c.cover = Cover::Package(None));
    let paths = changed(|c| c.cover = Cover::Paths(words(&["ccjin"])));
    assert_ne!(named, unnamed);
    assert_ne!(named, paths);
}

#[test]
fn a_cover_path_added_changes_the_bytes() {
    let one = changed(|c| c.cover = Cover::Paths(words(&["src"])));
    let two = changed(|c| c.cover = Cover::Paths(words(&["src", "tests"])));
    assert_ne!(one, two);
}

#[test]
fn an_env_value_changed_changes_the_bytes() {
    let one = changed(|c| c.env = env(&[("CI", "1")]));
    let other = changed(|c| c.env = env(&[("CI", "0")]));
    assert_ne!(one, other);
}
