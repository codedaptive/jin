// codechi:test zut
use super::cases::FileKind;
use super::changed_declared::changed_declared;
use super::selection::Selection;

#[test]
fn changed_declared_gives_a_changed_declared_file_its_reason_once() {
    let file = "a/tests/suite/main.rs";
    let changed = vec![file.to_string()];
    let mut already = Selection::default();
    already.files.insert(file.into(), vec!["new or changed test file".into()]);
    let mut failures = Vec::new();
    for (name, kind, changed, picked, want) in [
        ("declared and changed", FileKind::Declared, changed.clone(), Selection::default(), Some("new or changed test file")),
        ("declared, unchanged", FileKind::Declared, Vec::new(), Selection::default(), None),
        ("already picked", FileKind::Declared, changed.clone(), already, None),
        ("undeclared and changed", FileKind::Undeclared, changed.clone(), Selection::default(), None),
        ("product and changed", FileKind::Product, changed, Selection::default(), None),
    ] {
        let got = changed_declared(kind, file, &changed, &picked);
        if got.as_deref() != want {
            failures.push(format!("{name}: {got:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
