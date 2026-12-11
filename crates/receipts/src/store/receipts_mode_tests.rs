use super::ReceiptsMode;

#[test]
fn the_default_mode_is_shared() {
    assert_eq!(ReceiptsMode::default(), ReceiptsMode::Shared);
}
