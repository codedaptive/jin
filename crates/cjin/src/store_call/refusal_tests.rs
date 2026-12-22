// codechi:test zut
use super::*;
use cjin_store::ReadOnlyRefusal;

#[test]
fn refusal() {
    let call = StoreCall::saying(|_| panic!());
    assert_eq!(call.refusal(), None);
    call.refuse(&ReadOnlyRefusal::new("learn_program").to_string());
    assert!(call.refusal().unwrap().contains("learn_program"));
}
