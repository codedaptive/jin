use super::host_name;

#[test]
fn the_host_name_is_a_name_without_its_terminator() {
    let name = host_name();
    assert!(!name.is_empty());
    assert!(!name.contains('\0'), "{name:?}");
    assert_eq!(name.trim(), name);
}
