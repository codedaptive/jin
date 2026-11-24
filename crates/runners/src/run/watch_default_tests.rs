use std::time::Duration;

use super::Watch;

#[test]
fn the_default_is_the_spec_window_grace_tick_alive_line_and_no_pass_through() {
    assert_eq!(
        Watch::default(),
        Watch {
            hang_window: Duration::from_secs(600),
            tick: Duration::from_secs(1),
            kill_grace: Duration::from_secs(15),
            alive_every: Some(Duration::from_secs(60)),
            pass_through: false,
        }
    );
}
