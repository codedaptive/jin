use super::fixture_receipt::fixture_receipt;
use super::SealedReceipt;

fn sealed(text: &str) -> SealedReceipt {
    SealedReceipt { receipt: fixture_receipt(), text: text.into() }
}

#[test]
fn a_sealed_receipt_holds_its_receipt_and_text() {
    let held = sealed("{}\n");
    assert_eq!(held.receipt, fixture_receipt());
    assert_eq!(held.text, "{}\n");
}

#[test]
fn equal_only_when_receipt_and_text_both_are() {
    assert_eq!(sealed("{}\n"), sealed("{}\n"));
    assert_ne!(sealed("{}\n"), sealed("{} \n"));
    let mut other = sealed("{}\n");
    other.receipt.machine = "m2".into();
    assert_ne!(other, sealed("{}\n"));
}

#[test]
fn a_clone_is_independent_of_the_original() {
    let original = sealed("{}\n");
    let mut copy = original.clone();
    copy.text.push('x');
    copy.receipt.id = "ab".into();
    assert_eq!(original, sealed("{}\n"));
    assert_eq!(copy.text, "{}\nx");
    assert_eq!(copy.receipt.id, "ab");
}
