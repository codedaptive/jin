// codechi:test zut
use crate::listing_cut::ListingCut;

#[test]
fn walk_rank_rows() {
    let cut = ListingCut { visited: vec!["py:b".into(), "py:a".into()], ..ListingCut::default() };
    for (source, rank) in [("py:b", 0), ("py:a", 1), ("py:z", 2)] {
        assert_eq!(cut.walk_rank(source), rank, "{source}");
    }
}
