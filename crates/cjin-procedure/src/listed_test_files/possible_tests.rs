use super::ListedTestFiles;

#[test]
fn only_a_negative_answer_excludes_a_file() {
    let listed = ListedTestFiles {
        members: ["test.py".into()].into(),
        answered: ["test.py".into(), "helper.py".into()].into(),
        ..Default::default()
    };
    for (file, expected) in [("test.py", true), ("helper.py", false), ("unknown.py", true)] {
        assert_eq!(listed.possible(file), expected, "{file}");
    }
}
