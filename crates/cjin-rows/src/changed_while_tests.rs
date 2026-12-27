use crate::changed_while;

#[test]
fn changed_while_names_the_file_and_the_run_with_no_next_step_of_its_own() {
    for (file, id, expected) in [
        ("a/data", "py:t", "a/data changed while py:t ran."),
        (".config", "py:z/test_a.py::test_a", ".config changed while py:z/test_a.py::test_a ran."),
        ("src/lib.rs", "Listing sample", "src/lib.rs changed while Listing sample ran."),
    ] {
        assert_eq!(changed_while(file, id), expected, "{file} {id}");
    }
}
