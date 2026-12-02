use super::test_list_name;

#[test]
fn a_list_is_named_by_its_hash() {
    assert_eq!(test_list_name("7e4fa2eb8c7ac089"), "tests-7e4fa2eb8c7ac089.txt");
}
