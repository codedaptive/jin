use std::path::PathBuf;

use crate::receipt::{ReceiptFileError, Verdict};

use super::{test_receipt, DirectoryListing};

#[test]
fn the_default_listing_holds_no_receipts_and_no_refused_files() {
    let listing = DirectoryListing::default();
    assert!(listing.receipts.is_empty());
    assert!(listing.refused.is_empty());
}

#[test]
fn a_listing_holds_the_receipts_and_refused_files_it_was_given() {
    let (sealed, _) = test_receipt("unit", "linux-x86_64", 10, Verdict::Proven, &["t::a"]);
    let refused = ReceiptFileError::NotJson { path: PathBuf::from("validation/tensile/unit/x.json") };
    let listing = DirectoryListing { receipts: vec![sealed.receipt.clone()], refused: vec![refused.clone()] };
    assert_eq!(listing.receipts, vec![sealed.receipt]);
    assert_eq!(listing.refused, vec![refused]);
}

#[test]
fn listings_with_other_receipts_or_other_refused_files_differ() {
    let (first, _) = test_receipt("unit", "linux-x86_64", 10, Verdict::Proven, &["t::a"]);
    let (second, _) = test_receipt("unit", "macos-aarch64", 20, Verdict::Failed, &["t::a"]);
    let base = DirectoryListing { receipts: vec![first.receipt.clone()], refused: Vec::new() };
    let other_receipt = DirectoryListing { receipts: vec![second.receipt], refused: Vec::new() };
    let other_refused = DirectoryListing {
        receipts: vec![first.receipt],
        refused: vec![ReceiptFileError::NotJson { path: PathBuf::from("validation/tensile/unit/x.json") }],
    };
    assert_ne!(base, other_receipt);
    assert_ne!(base, other_refused);
    assert_ne!(base, DirectoryListing::default());
}

#[test]
fn a_cloned_listing_equals_the_original() {
    let (sealed, _) = test_receipt("unit", "linux-x86_64", 10, Verdict::Proven, &["t::a"]);
    let listing = DirectoryListing {
        receipts: vec![sealed.receipt],
        refused: vec![ReceiptFileError::NotJson { path: PathBuf::from("validation/tensile/unit/x.json") }],
    };
    let copy = listing.clone();
    assert_eq!(copy, listing);
    assert_eq!(copy.receipts.len(), 1);
    assert_eq!(copy.refused.len(), 1);
}
