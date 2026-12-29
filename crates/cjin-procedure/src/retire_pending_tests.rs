use super::retire_cleared;

#[test]
fn maps_cleared_result() {
    for (input, expected) in [
        (Ok(()), Ok(())),
        (Err("disk full"), Err("4:disk full")),
        (
            Err("store opened read-only, write refused: clear_pending"),
            Err("4:a write reached a store Jin opened read-only and the store refused it (clear_pending).\ntool fault: internal; slower path: the tests run by their own tool, without Jin"),
        ),
    ] {
        assert_eq!(retire_cleared(input.map_err(str::to_owned)), expected.map_err(str::to_owned), "{input:?}");
    }
}
