use super::check_report_from_check::check_report_from_check;
use crate::report::{CheckReport, Verdict};
use checks::{Check, Cover, Kind};
use std::collections::BTreeMap;
use receipts::Verdict as R;

pub(super) fn check(id: &str, run: &[&str], tools: &[&str]) -> Check {
    Check {
        id: id.into(),
        file: "tensile.toml".into(),
        line: 2,
        col: 6,
        run: run.iter().map(|w| (*w).to_string()).collect(),
        kind: Kind::Test,
        runner: None,
        cover: Cover::Repository,
        starts: None,
        also: Vec::new(),
        outside: Vec::new(),
        ignore: Vec::new(),
        env: BTreeMap::new(),
        tools: tools.iter().map(|w| (*w).to_string()).collect(),
        level: None,
        limit_secs: None,
        results: None,
        broken_when: Vec::new(),
        platforms: Vec::new(),
        fresh: None,
        parallel: false,
        signed: false,
    }
}

fn all_installed(_: &str) -> bool {
    true
}

#[test]
fn a_sound_check_is_unproven_with_its_runner_and_cover() {
    let c = Check {
        kind: Kind::Command,
        level: Some("unit".into()),
        runner: Some("cargo".into()),
        ..check("demo", &["cargo", "test"], &[])
    };
    assert_eq!(
        check_report_from_check(&c, &all_installed),
        CheckReport {
            id: "demo".into(),
            kind: "command".into(),
            level: Some("unit".into()),
            verdict: Verdict::Unproven,
            reason: Some("runner cargo; covers the whole repository".into()),
            ..CheckReport::default()
        }
    );
}

#[test]
fn every_kind_has_its_word() {
    let words: Vec<String> = [Kind::Test, Kind::Command, Kind::Drive, Kind::Measure, Kind::Model]
        .into_iter()
        .map(|kind| check_report_from_check(&Check { kind, ..check("a", &["make"], &[]) }, &all_installed).kind)
        .collect();
    assert_eq!(words, vec!["test", "command", "drive", "measure", "model"]);
}

#[test]
fn no_runner_and_listed_paths_are_named() {
    let c = Check { cover: Cover::Paths(vec!["src".into(), "Cargo.toml".into()]), ..check("a", &["make"], &[]) };
    let r = check_report_from_check(&c, &all_installed);
    assert_eq!(r.reason.as_deref(), Some("runner none; covers src, Cargo.toml"));
    assert_eq!(r.covers, vec!["src", "Cargo.toml"]);
}

#[test]
fn a_named_package_and_its_own_package() {
    let named = Check { cover: Cover::Package(Some("store".into())), ..check("a", &["make"], &[]) };
    let own = Check { cover: Cover::Package(None), ..check("b", &["make"], &[]) };
    let reason = |c: &Check| check_report_from_check(c, &all_installed).reason;
    assert_eq!(reason(&named).as_deref(), Some("runner none; covers package store"));
    assert_eq!(reason(&own).as_deref(), Some("runner none; covers its package"));
    assert_eq!(check_report_from_check(&own, &all_installed).covers, Vec::<String>::new());
}

#[test]
fn a_missing_program_is_not_available() {
    let r = check_report_from_check(&check("a", &["cargo", "test"], &["docker"]), &|p| p != "cargo");
    assert_eq!(r.verdict, Verdict::Receipt(R::NotAvailable));
    assert_eq!(r.missing_tool.as_deref(), Some("cargo"));
    assert_eq!(r.reason.as_deref(), Some("cargo is not installed"));
}

#[test]
fn the_first_missing_one_is_named_in_order() {
    let r = check_report_from_check(&check("a", &["cargo"], &["node", "docker"]), &|p| p == "cargo");
    assert_eq!(r.missing_tool.as_deref(), Some("node"));
    assert_eq!(r.reason.as_deref(), Some("node is not installed"));
}

#[test]
fn a_program_given_as_a_path_is_not_looked_up() {
    let r = check_report_from_check(&check("a", &["./scripts/test.sh"], &["jq"]), &|p| p == "jq");
    assert_eq!(r.verdict, Verdict::Unproven);
    assert_eq!(r.missing_tool, None);
}

#[test]
fn a_missing_tool_keeps_id_kind_and_level() {
    let c = Check { level: Some("integration".into()), ..check("web", &["make"], &["docker"]) };
    let r = check_report_from_check(&c, &|p| p == "make");
    assert_eq!((r.id.as_str(), r.kind.as_str(), r.level.as_deref()), ("web", "test", Some("integration")));
}
