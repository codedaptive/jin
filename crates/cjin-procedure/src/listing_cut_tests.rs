// codechi:test zut
use crate::listing_cut::ListingCut;

#[test]
fn a_listing_nothing_cut_holds_nothing() {
    let ListingCut { end, later_end, stops, late, causes, unclassified } = ListingCut::default();
    assert_eq!(end, None);
    assert_eq!(later_end, None);
    assert_eq!(stops, [""; 0]);
    assert_eq!(late, []);
    assert_eq!(causes, [""; 0]);
    assert_eq!(unclassified, []);
}
