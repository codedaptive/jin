use crate::{settings_from_named, settings_from_places, PlaceRead};
use cjin_cases::ToolFault;
use std::io::ErrorKind;
use std::path::Path;

const SETTINGS: &str = "levels = [\"zut\", \"zit\"]\n";

fn unreadable(kind: ErrorKind, error: &str) -> PlaceRead {
    PlaceRead::Unreadable { kind, error: error.into() }
}

fn assert_bad_config(error: &str, parts: &[&str]) {
    assert_eq!(ToolFault::from_text(error).unwrap().reason, "bad-config");
    let cause = ToolFault::cause(error).unwrap();
    for part in parts {
        assert!(cause.contains(part), "missing {part:?} in {cause:?}");
    }
}

#[test]
fn code_chi_permission_denied_is_bad_config() {
    let read = unreadable(ErrorKind::PermissionDenied, "chi permission denied");
    let error = settings_from_places(read, PlaceRead::Absent).unwrap_err();
    assert_bad_config(&error, &[".code-chi/jin.toml", "chi permission denied"]);
}

#[test]
fn code_chi_not_a_directory_is_absent() {
    let read = unreadable(ErrorKind::NotADirectory, "not a directory");
    let file = settings_from_places(read, PlaceRead::Text(SETTINGS.into())).unwrap().unwrap();
    assert_eq!(file.name, "jin.toml");
}

#[test]
fn code_chi_not_found_is_absent() {
    let read = unreadable(ErrorKind::NotFound, "not found");
    assert!(settings_from_places(read, PlaceRead::Absent).unwrap().is_none());
}

#[test]
fn legacy_not_found_is_not_absent() {
    let read = unreadable(ErrorKind::NotFound, "legacy gone");
    let error = settings_from_places(PlaceRead::Absent, read).unwrap_err();
    assert_bad_config(&error, &["jin.toml", "legacy gone"]);
}

#[test]
fn named_absent_is_bad_config() {
    let error = settings_from_named(PlaceRead::Absent, Path::new("/tmp/chosen.toml")).unwrap_err();
    assert_bad_config(&error, &["/tmp/chosen.toml"]);
}

#[test]
fn named_not_found_is_bad_config() {
    let read = unreadable(ErrorKind::NotFound, "chosen gone");
    let error = settings_from_named(read, Path::new("/tmp/chosen.toml")).unwrap_err();
    assert_bad_config(&error, &["/tmp/chosen.toml", "chosen gone"]);
}
