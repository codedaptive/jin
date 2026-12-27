// codechi:test zit
use std::io::ErrorKind;
use std::time::Duration;

use super::{check_rows, Row};
use super::super::shown::Shown;

#[test]
fn hand_off_wait_polls_until_a_stop_or_end_is_shown() {
    use Shown::{Ended, Nothing, Stopped};
    let rows: Vec<Row> = vec![
        (
            "nothing then stopped", None, Duration::from_secs(60),
            vec![Ok(Nothing), Ok(Nothing), Ok(Stopped)].into(), 1, vec![false, false, false],
        ),
        (
            "interrupted and nothing then ended", None, Duration::from_secs(60),
            vec![Err(ErrorKind::Interrupted.into()), Ok(Nothing), Ok(Ended)].into(),
            0, vec![false, false, false],
        ),
    ];
    check_rows(rows);
}
