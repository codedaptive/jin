// codechi:test zut
use super::node_selection;

#[test]
fn one_file_argument_and_every_selected_node_in_order() {
    let mut many: Vec<_> = (0..250).map(|i| format!("tests/test_a.py::test_{i}")).collect();
    many[0] = "tests/test_a.py::Class::test".into();
    many[249] = "tests/test_a.py::test_p[1-2]".into();
    for (nodes, path, count, single) in [
        (many, "tests/test_a.py", 250, None),
        (vec!["b.py::test_one".into()], "b.py", 1, Some("b.py::test_one\n")),
        (vec!["c.py".into()], "c.py", 1, Some("c.py\n")),
    ] {
        let (file, text) = node_selection(&nodes);
        assert_eq!(file, path);
        assert_eq!(text.lines().count(), count);
        assert!(text.ends_with('\n'));
        assert!(text.split_terminator('\n').eq(nodes.iter().map(String::as_str)));
        if let Some(expected) = single {
            assert_eq!(text, expected);
        }
    }
}
