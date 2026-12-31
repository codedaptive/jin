// codechi:test zut
use super::{name_startup, Text};

#[test]
fn startup_is_named_by_its_link_not_just_its_owner() {
    let mut unread = Vec::new();
    name_startup("cargo:startup", "h", &mut unread);
    assert_eq!(unread.len(), 1);
    assert_eq!(unread[0].unread.name, "the startup inputs of cargo");
    assert_eq!(unread[0].key, ["inputs", "input_links", "group", "cargo:startup", "h"].map(|s| Some(Text(s.into()))));
}
