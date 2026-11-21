use super::now_ms;

#[test]
fn now_is_after_2026_11_01() {
    // 2026-11-01T00:00:00Z is 1_793_491_200 seconds after the epoch.
    assert!(now_ms() > 1_793_491_200_000);
}
