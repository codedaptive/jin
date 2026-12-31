// codechi:test zut
use super::owner_rank::owner_rank;

#[test]
fn tests_come_first_then_owner_name_then_scope() {
    let mut owners = [("inventory", "a"), ("test", "z"), ("group", "b"), ("test", "m"), ("group", "a")];
    owners.sort_unstable_by_key(|&(scope, owner)| owner_rank(scope, owner));
    assert_eq!(owners, [("test", "m"), ("test", "z"), ("group", "a"), ("inventory", "a"), ("group", "b")]);
}
