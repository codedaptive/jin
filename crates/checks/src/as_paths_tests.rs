use toml::de::DeTable;

use crate::as_paths::as_paths;
use crate::value_error::ValueError;

fn read(text: &str, dir: &str, may_leave: bool, covering: bool, globs: bool) -> Result<Vec<String>, ValueError> {
    let doc = DeTable::parse(text).unwrap();
    as_paths(doc.get_ref().get("p").unwrap(), "p", dir, may_leave, covering, globs)
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|s| s.to_string()).collect()
}

#[test]
fn globs_follow_covering_and_field_rules() {
    let cases = [
        (
            "cover globs resolved in order", "p = [\"src\", \"fixtures/*.json\"]", "crates/x", true, true,
            Ok(strings(&["crates/x/src", "crates/x/fixtures/*.json"])),
        ),
        (
            "recursive glob refused", "p = [\"src/**\"]", ".", true, true,
            Err(ValueError {
                at: 5,
                what: "a glob may not use **".to_string(),
                fix: "a glob covers everything under what it matches; write crates/*/src".to_string(),
            }),
        ),
        (
            "receipt glob refused", "p = [\"validation/jin/*.json\"]", ".", true, true,
            Err(ValueError {
                at: 5,
                what: "validation/jin/, .jin/ and jin.toml are never covered".to_string(),
                fix: "remove this path".to_string(),
            }),
        ),
        (
            "resolved receipt glob refused", "p = [\"jin/*\"]", "validation", true, true,
            Err(ValueError {
                at: 5,
                what: "validation/jin/, .jin/ and jin.toml are never covered".to_string(),
                fix: "remove this path".to_string(),
            }),
        ),
        (
            "check file glob refused", "p = [\"crates/*/jin.toml\"]", ".", true, true,
            Err(ValueError {
                at: 5,
                what: "validation/jin/, .jin/ and jin.toml are never covered".to_string(),
                fix: "remove this path".to_string(),
            }),
        ),
        (
            "also glob refused", "p = [\"src/*.rs\"]", ".", true, false,
            Err(ValueError {
                at: 5,
                what: "also takes paths, not globs".to_string(),
                fix: "name the path, or move the glob to covers".to_string(),
            }),
        ),
        (
            "non-covering path unchanged", "p = [\"a*b\"]", ".", false, false,
            Ok(strings(&["a*b"])),
        ),
    ];
    for (name, text, dir, covering, globs, expected) in cases {
        assert_eq!(read(text, dir, false, covering, globs), expected, "{name}");
    }
}

#[test]
fn paths_resolve_from_the_file_folder_to_normalised_repository_paths_in_order() {
    let got = read("p = [\"src/\", \"../y/lib.rs\", \".\"]", "crates/x", false, true, true);
    assert_eq!(got, Ok(strings(&["crates/x/src", "crates/y/lib.rs", "crates/x"])));
    assert_eq!(read("p = [\"a/./b/\", \"c/..\"]", ".", false, true, true), Ok(strings(&["a/b", "."])));
}

#[test]
fn a_path_above_the_root_is_an_error_at_its_item() {
    let expected = ValueError {
        at: 11,
        what: "the path leaves the repository".to_string(),
        fix: "name a path inside the repository, or list it in outside".to_string(),
    };
    assert_eq!(read("p = [\"ok\", \"../sib\"]", ".", false, false, false), Err(expected));
}

#[test]
fn an_absolute_path_is_an_error_at_its_item() {
    let expected = ValueError {
        at: 5,
        what: "the path is absolute".to_string(),
        fix: "write it relative to the file's folder".to_string(),
    };
    assert_eq!(read("p = [\"/etc\"]", ".", false, false, false), Err(expected));
}

#[test]
fn with_may_leave_paths_may_leave_the_repository_or_be_absolute() {
    let got = read("p = [\"../sib/\", \"/opt/x/../y\"]", ".", true, false, false);
    assert_eq!(got, Ok(strings(&["../sib", "/opt/y"])));
    assert_eq!(read("p = [\"../../z\"]", "crates", true, false, false), Ok(strings(&["../z"])));
}

#[test]
fn covering_paths_may_not_name_what_is_never_covered() {
    let expected = ValueError {
        at: 5,
        what: "validation/jin/, .jin/ and jin.toml are never covered".to_string(),
        fix: "remove this path".to_string(),
    };
    assert_eq!(read("p = [\"validation/jin/r\"]", ".", false, true, true), Err(expected.clone()));
    assert_eq!(read("p = [\".jin\"]", ".", false, true, true), Err(expected.clone()));
    // Resolved first: `jin` in the folder `validation` is validation/jin.
    assert_eq!(read("p = [\"jin/\"]", "validation", false, true, true), Err(expected.clone()));
    assert_eq!(read("p = [\"jin.toml\"]", ".", false, true, true), Err(expected.clone()));
    assert_eq!(read("p = [\"tests/jin.toml\"]", "crates/x", false, true, true), Err(expected));
}

#[test]
fn paths_that_do_not_cover_may_name_the_receipt_folders() {
    let got = read("p = [\"validation/jin/r\", \".jin\"]", ".", false, false, false);
    assert_eq!(got, Ok(strings(&["validation/jin/r", ".jin"])));
}

#[test]
fn a_value_that_is_not_a_list_of_strings_is_an_error() {
    let expected = ValueError {
        at: 4,
        what: "`p` is not a list of strings".to_string(),
        fix: "write p = [\"...\"]".to_string(),
    };
    assert_eq!(read("p = \"src\"", ".", false, true, true), Err(expected));
}
