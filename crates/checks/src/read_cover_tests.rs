use toml::de::DeTable;

use crate::read_cover::read_cover;
use crate::value_error::ValueError;
use crate::Cover;

fn read(text: &str, dir: &str) -> (Cover, Vec<ValueError>) {
    let doc = DeTable::parse(text).unwrap();
    let mut errors = Vec::new();
    let cover = read_cover(doc.get_ref(), dir, &mut errors);
    (cover, errors)
}

fn package_needs_covers(at: usize) -> ValueError {
    ValueError {
        at,
        what: "package needs covers = \"package\"".to_string(),
        fix: "set covers = \"package\", or remove package".to_string(),
    }
}

#[test]
fn no_covers_is_the_whole_repository() {
    assert_eq!(read("id = \"a\"", "crates/x"), (Cover::Repository, Vec::new()));
}

#[test]
fn covers_package_is_recorded_with_its_package_when_given() {
    assert_eq!(read("covers = \"package\"", "."), (Cover::Package(None), Vec::new()));
    let with = "covers = \"package\"\npackage = \"store\"";
    assert_eq!(read(with, "."), (Cover::Package(Some("store".to_string())), Vec::new()));
}

#[test]
fn a_covers_list_is_resolved_from_the_file_folder() {
    let (cover, errors) = read("covers = [\"src/\", \"../shared\"]", "crates/x");
    assert_eq!(cover, Cover::Paths(vec!["crates/x/src".to_string(), "crates/shared".to_string()]));
    assert_eq!(errors, Vec::new());
}

#[test]
fn package_without_covers_package_is_an_error_at_package() {
    assert_eq!(read("package = \"p\"", ".").1, vec![package_needs_covers(10)]);
    // `covers = [...]` is 16 bytes and a newline, so `package`'s value starts at 27.
    assert_eq!(read("covers = [\"src\"]\npackage = \"p\"", ".").1, vec![package_needs_covers(27)]);
}

#[test]
fn a_covers_string_other_than_package_is_an_error_at_covers() {
    let expected = ValueError {
        at: 9,
        what: "`covers` is not a list of paths or \"package\"".to_string(),
        fix: "write covers = [\"path/\"] or covers = \"package\"".to_string(),
    };
    assert_eq!(read("covers = \"src\"", "."), (Cover::Repository, vec![expected]));
}

#[test]
fn covers_may_not_name_the_receipt_folders() {
    let (_, errors) = read("covers = [\".tensile/x\"]", ".");
    let expected = ValueError {
        at: 10,
        what: "validation/tensile/ and .tensile/ are never covered".to_string(),
        fix: "remove this path".to_string(),
    };
    assert_eq!(errors, vec![expected]);
}

#[test]
fn an_empty_covers_list_is_an_error_at_covers() {
    let expected = ValueError {
        at: 9,
        what: "`covers` is an empty list, so it covers nothing".to_string(),
        fix: "name the paths it covers, or leave covers out for the whole repository".to_string(),
    };
    assert_eq!(read("covers = []", "crates/x"), (Cover::Repository, vec![expected]));
}

#[test]
fn covers_dot_is_the_file_folder() {
    assert_eq!(read("covers = [\".\"]", "."), (Cover::Paths(vec![".".to_string()]), Vec::new()));
    assert_eq!(read("covers = [\".\"]", "crates/x"), (Cover::Paths(vec!["crates/x".to_string()]), Vec::new()));
}
