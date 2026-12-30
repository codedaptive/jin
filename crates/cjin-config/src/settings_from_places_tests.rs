use crate::{settings_from_places, PlaceRead};
use cjin_cases::ToolFault;
use std::io::ErrorKind;

const SETTINGS: &str = "levels = [\"zut\", \"zit\"]\noutside = [\"vendor\"]\n";

fn table(text: &str) -> toml::Table {
    text.parse().unwrap()
}

enum Expected {
    Missing,
    Fault(&'static str, &'static [&'static str]),
    Both(&'static [&'static str]),
    ReadErrors(&'static [&'static str]),
}

fn check(code_chi: PlaceRead, legacy: PlaceRead, expected: Expected) {
    let result = settings_from_places(code_chi, legacy);
    let (reason, parts) = match expected {
        Expected::Missing => {
            assert!(result.unwrap().is_none());
            return;
        }
        Expected::Fault(reason, parts) => (reason, parts),
        Expected::Both(parts) | Expected::ReadErrors(parts) => ("bad-config", parts),
    };
    let error = result.unwrap_err();
    let fault = ToolFault::from_text(&error).unwrap();
    assert_eq!(fault.reason, reason);
    let cause = ToolFault::cause(&error).unwrap();
    if matches!(expected, Expected::ReadErrors(_)) {
        assert_eq!(cause.lines().collect::<Vec<_>>(), parts);
        assert!(!fault.slower_path.contains("keep one"), "{error}");
        return;
    }
    if matches!(expected, Expected::Both(_)) {
        let diagnosis = cause.lines().next().unwrap();
        assert!(diagnosis.contains(".code-chi/jin.toml") && diagnosis.matches("jin.toml").count() >= 2, "{cause}");
        assert!(fault.slower_path.contains("keep one") && fault.slower_path.contains("same command"), "{error}");
    }
    for part in parts {
        assert!(cause.contains(part), "missing {part:?} in {cause:?}");
    }
}

macro_rules! rows {
    ($($name:ident: ($chi:expr, $legacy:expr, $expected:expr)),+ $(,)?) => {
        $(#[test] fn $name() { check($chi, $legacy, $expected); })+
    };
}

rows! {
    both_present: (PlaceRead::Table(table(SETTINGS)), PlaceRead::Text(SETTINGS.into()), Expected::Both(&[])),
    undecodable_code_chi_with_legacy: (
        PlaceRead::Undecodable { error: "invalid UTF-8".into() }, PlaceRead::Text(SETTINGS.into()),
        Expected::Both(&[".code-chi/jin.toml: invalid UTF-8"])
    ),
    unsearchable_code_chi_with_legacy: (
        PlaceRead::Unreadable { kind: ErrorKind::PermissionDenied, error: "search denied".into() }, PlaceRead::Text(SETTINGS.into()),
        Expected::ReadErrors(&[".code-chi/jin.toml: search denied"])
    ),
    unreadable_legacy_with_code_chi: (
        PlaceRead::Table(table(SETTINGS)), PlaceRead::Unreadable { kind: ErrorKind::PermissionDenied, error: "legacy denied".into() },
        Expected::ReadErrors(&["jin.toml: legacy denied"])
    ),
    decode_and_read_errors_keep_their_paths: (
        PlaceRead::Undecodable { error: "invalid UTF-8".into() },
        PlaceRead::Unreadable { kind: ErrorKind::PermissionDenied, error: "legacy denied".into() },
        Expected::ReadErrors(&[".code-chi/jin.toml: invalid UTF-8", "jin.toml: legacy denied"])
    ),
    legacy_migration_steps: (
        PlaceRead::Absent, PlaceRead::Text("[[check]]".into()),
        Expected::Fault("old-config", &["levels = [\"zut\", \"zit\", \"rit\"]", "[[runner]]", "name", "kind", "roots", "cjin init --undeclared"])
    ),
    neither_present: (PlaceRead::Absent, PlaceRead::Absent, Expected::Missing),
    legacy_unreadable: (PlaceRead::Absent, PlaceRead::Unreadable { kind: ErrorKind::PermissionDenied, error: "legacy denied".into() }, Expected::Fault("bad-config", &["jin.toml"])),
    code_chi_undecodable: (PlaceRead::Undecodable { error: "decoder says broken table".into() }, PlaceRead::Absent, Expected::Fault("bad-config", &[".code-chi/jin.toml", "decoder says broken table"])),
    legacy_syntax_error: (PlaceRead::Absent, PlaceRead::Text("levels = !\n".into()), Expected::Fault("bad-config", &["jin.toml", "TOML parse error", "line 1"])),
    legacy_syntax_with_check_header: (PlaceRead::Absent, PlaceRead::Text("[[check]]\nname = !\n".into()), Expected::Fault("bad-config", &["jin.toml", "TOML parse error", "line 2"])),
    code_chi_limit_validation: (PlaceRead::Table(table("[limits]\ntest = 0\n")), PlaceRead::Absent, Expected::Fault("bad-config", &[".code-chi/jin.toml: [limits] test:"])),
}

#[test]
fn same_invalid_table_has_the_same_validation_in_both_places() {
    let invalid = table("[limits]\ntest = 0\n");
    let chi = settings_from_places(PlaceRead::Table(invalid.clone()), PlaceRead::Absent).err().unwrap();
    let legacy = settings_from_places(PlaceRead::Absent, PlaceRead::Table(invalid)).err().unwrap();
    assert_eq!(ToolFault::from_text(&chi).unwrap().reason, "bad-config");
    assert_eq!(ToolFault::from_text(&legacy).unwrap().reason, "bad-config");
    let chi_cause = ToolFault::cause(&chi).unwrap();
    let legacy_cause = ToolFault::cause(&legacy).unwrap();
    let chi_detail = chi_cause.strip_prefix(".code-chi/jin.toml: ").unwrap();
    let legacy_detail = legacy_cause.strip_prefix("jin.toml: ").unwrap();
    assert!(chi_detail.starts_with("[limits] test:"), "{chi_detail}");
    assert_eq!(chi_detail, legacy_detail);
}
