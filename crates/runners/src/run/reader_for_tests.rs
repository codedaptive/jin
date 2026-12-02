use checks::Kind;

use super::reader::Reader;
use super::reader_for::reader_for;
use super::test_check::check;

#[test]
fn a_command_check_is_read_as_a_command() {
    assert_eq!(reader_for(&check(Kind::Command, None, &["make", "lint"])), Ok(Reader::Command));
}

#[test]
fn a_cargo_test_check_is_read_by_cargo() {
    assert_eq!(reader_for(&check(Kind::Test, Some("cargo"), &["cargo", "test"])), Ok(Reader::Cargo));
}

#[test]
fn a_junit_test_check_is_read_from_its_results() {
    assert_eq!(reader_for(&check(Kind::Test, Some("junit"), &["./gradlew", "test"])), Ok(Reader::Junit));
}

#[test]
fn a_test_check_with_another_runner_names_that_runner() {
    assert_eq!(reader_for(&check(Kind::Test, Some("tap"), &["tap", "test"])), Err("tap".to_string()));
}

#[test]
fn a_test_check_with_no_runner_names_its_programs_base_name() {
    assert_eq!(
        reader_for(&check(Kind::Test, None, &["tools/bin/pytest", "-q"])),
        Err("a test runner for pytest".to_string())
    );
    assert_eq!(
        reader_for(&check(Kind::Test, None, &["C:\\x\\vitest.cmd", "-q"])),
        Err("a test runner for vitest".to_string())
    );
}

#[test]
fn drives_measures_and_models_name_their_runner() {
    assert_eq!(reader_for(&check(Kind::Drive, None, &["drive"])), Err("the drive runner".to_string()));
    assert_eq!(reader_for(&check(Kind::Measure, None, &["bench"])), Err("the measure runner".to_string()));
    assert_eq!(reader_for(&check(Kind::Model, None, &["tla"])), Err("the model runner".to_string()));
}
