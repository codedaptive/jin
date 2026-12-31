// codechi:test zut
use crate::store_call::StoreCall;

#[test]
fn why_unusable() {
    let call = StoreCall::saying(|_| {});
    assert_eq!(call.why_unusable(), None);
    call.missing("4:locked");
    assert_eq!(call.why_unusable().as_deref(), Some("locked"));
    call.missing("later");
    assert_eq!(call.why_unusable().as_deref(), Some("locked"));
}
