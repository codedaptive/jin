// codechi:test zut
use std::collections::VecDeque;
use std::io::{self, ErrorKind};
use std::time::Duration;

use super::hand_off_wait::hand_off_wait;
use super::shown::Shown;

type Row = (&'static str, Option<bool>, Duration, VecDeque<io::Result<Shown>>, usize, Vec<bool>);

fn check_rows(rows: impl IntoIterator<Item = Row>) {
    for (name, traced, timeout, mut answers, expected_detaches, expected_blocks) in rows {
        let mut blocks = Vec::new();
        let mut detaches = 0;
        hand_off_wait(
            traced,
            timeout,
            |block| {
                blocks.push(block);
                answers.pop_front().unwrap_or_else(|| panic!("{name}: wait past script"))
            },
            || detaches += 1,
        );
        assert_eq!(detaches, expected_detaches, "{name}: detaches");
        assert_eq!(blocks, expected_blocks, "{name}: wait arguments");
        assert!(answers.is_empty(), "{name}: unused wait answers");
    }
}

#[test]
fn hand_off_wait_selects_waits_and_detaches() {
    use Shown::{Ended, Nothing, Stopped};
    let rows: Vec<Row> = vec![
        ("not traced", Some(false), Duration::ZERO, vec![].into(), 0, vec![]),
        ("traced and stopped", Some(true), Duration::ZERO, vec![Ok(Stopped)].into(), 1, vec![true]),
        ("traced and ended", Some(true), Duration::ZERO, vec![Ok(Ended)].into(), 0, vec![true]),
        ("traced and nothing", Some(true), Duration::ZERO, vec![Ok(Nothing)].into(), 1, vec![true]),
        (
            "traced interrupted then stopped", Some(true), Duration::ZERO,
            vec![Err(ErrorKind::Interrupted.into()), Ok(Stopped)].into(), 1, vec![true, true],
        ),
        (
            "traced wait error", Some(true), Duration::ZERO,
            vec![Err(ErrorKind::NotFound.into())].into(), 1, vec![true],
        ),
        (
            "status read fails", super::traced_by::traced_by(Err(io::ErrorKind::PermissionDenied.into())),
            Duration::ZERO, vec![Ok(Nothing)].into(), 1, vec![false],
        ),
        ("unreadable and nothing", None, Duration::ZERO, vec![Ok(Nothing)].into(), 1, vec![false]),
        ("unreadable and ended", None, Duration::ZERO, vec![Ok(Ended)].into(), 0, vec![false]),
        ("unreadable and stopped", None, Duration::ZERO, vec![Ok(Stopped)].into(), 1, vec![false]),
        (
            "unreadable wait error", None, Duration::ZERO,
            vec![Err(ErrorKind::Other.into())].into(), 1, vec![false],
        ),
    ];
    check_rows(rows);
}

mod integration;
