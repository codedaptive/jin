// codechi:test zit
mod stand_ins;

use stand_ins::{id, ran, Repo};

fn check(change: &str, level: &str, zone: Option<&str>) {
    let mut repo = Repo::new();
    let file = "lib/test_loose.py";
    repo.edit(file, "1");
    if change != "added" {
        repo.base.insert(file.into(), "1".into());
    }
    if change == "edited" {
        repo.edit(file, "2");
    }
    repo.declared.push((file.into(), "zit".into()));
    repo.outcomes.insert(id(file), "pass".into());
    repo.roots.push("lib".into());
    repo.edit("a/src.py", "2");
    let (report, proved) = repo.prove(level, zone, false, false);
    proved.unwrap();
    let warning = report.findings.iter().find(|line| line.contains(
        "lib/test_loose.py declares level zit, a zone level, but lies in no zone"
    ));
    let left_out = report.faults.iter().any(|fault| fault.reason == "left-out");
    if level == "rit" {
        assert_eq!(report.exit, 0, "{change} {level}: {}", report.text());
        assert!(!left_out, "{change} {level}: {}", report.text());
        if change != "unchanged" {
            assert!(warning.is_some(), "{change} {level}: {}", report.text());
            assert!(ran(&report).contains(&id(file)), "{change} {level}: {}", report.text());
        }
    } else if change == "unchanged" {
        assert_eq!(report.exit, 0, "{change} {level}: {}", report.text());
        assert!(!left_out, "{change} {level}: {}", report.text());
    } else {
        assert_eq!(report.exit, 4, "{change} {level} {zone:?}: {}", report.text());
        assert!(left_out, "{change} {level} {zone:?}: {}", report.text());
        let line = warning.unwrap_or_else(|| panic!("{change} {level} {zone:?}: {}", report.text()));
        assert!(line.contains("paths = [") && line.contains("codechi:test rit"), "{line}");
        assert!(!ran(&report).contains(&id(file)), "{change} {level}: {}", report.text());
    }
}

macro_rules! rows {
    ($($name:ident: ($change:literal, $level:literal, $zone:expr)),+ $(,)?) => {
        $(#[test] fn $name() { check($change, $level, $zone); })+
    };
}

rows! {
    added_zut: ("added", "zut", None),
    added_zit: ("added", "zit", None),
    added_zut_zone_a: ("added", "zut", Some("a")),
    added_zit_zone_a: ("added", "zit", Some("a")),
    edited_zut: ("edited", "zut", None),
    edited_zit: ("edited", "zit", None),
    edited_zut_zone_a: ("edited", "zut", Some("a")),
    edited_zit_zone_a: ("edited", "zit", Some("a")),
    added_rit: ("added", "rit", None),
    edited_rit: ("edited", "rit", None),
    unchanged_zut: ("unchanged", "zut", None),
    unchanged_zit: ("unchanged", "zit", None),
    unchanged_rit: ("unchanged", "rit", None),
}
