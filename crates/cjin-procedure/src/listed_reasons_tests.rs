// codechi:test zut
use crate::cases::{FileKind, Listed};
use crate::listed_reasons::listed_reasons;
use crate::selection::Selection;
use cjin_cases::{TestCase, TestKind};

const REACHED: &str = "a file of its test target a/unit changed or was reached; Ting could not place it in a file";
const MAY: &str = "a file its test target a/unit may be built from changed or was reached; the call was stopped before its runner could say";

#[test]
fn listed_reasons_ask_the_target_only_for_a_test_placed_in_a_folder() {
    let built = |folder: &[String], file: &str| {
        assert_eq!(folder, ["a/unit"]);
        file == "shared/x.rs"
    };
    for (label, file, uncertain, changed, answered, expected) in [
        ("a changed file outside its folder that its target builds", "a/unit/", None, "shared/x.rs", true, vec![REACHED]),
        ("a changed file its runner could not say about", "a/unit/", None, "shared/x.rs", false, vec![MAY]),
        ("a changed file inside its folder that its target does not build", "a/unit/", None, "a/unit/notes.md", true, vec![]),
        ("an uncertain file its target builds", "a/unit/", Some("shared/x.rs"), "b/y.rs", true, vec![REACHED]),
        ("a test placed in a file", "a/unit/t.rs", None, "shared/x.rs", true, vec![]),
        ("its own file, uncertain", "a/unit/t.rs", Some("a/unit/t.rs"), "b/y.rs", true, vec![]),
    ] {
        let case = TestCase { id: "py:t".into(), runner: "py".into(), kind: TestKind::Pytest { node: "t".into() } };
        let listed = Listed { case, file: file.into(), kind: FileKind::Product, holder: None };
        let mut picked = Selection::default();
        if let Some(file) = uncertain {
            Selection::add(&mut picked.uncertain, file, "reached through uncertain edges".into());
        }
        assert_eq!(listed_reasons(&listed, &picked, &[changed.to_string()], answered, &built), expected, "{label}");
    }
}

#[test]
fn a_holder_pick_reaches_its_test_even_when_the_target_does_not() {
    let holder = "a/test_gone.py";
    let case = TestCase { id: "py:a/sub/::lost".into(), runner: "py".into(), kind: TestKind::Pytest { node: "a/sub/::lost".into() } };
    let listed = Listed { case, file: "a/sub/".into(), kind: FileKind::Target, holder: Some(holder.into()) };
    let mut picked = Selection::default();
    Selection::add(&mut picked.files, holder, "new or changed test file".into());
    for answered in [true, false] {
        assert_eq!(listed_reasons(&listed, &picked, &[holder.into()], answered, &|_, _| false), ["new or changed test file"]);
    }
}
