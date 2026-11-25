use std::cell::Cell;
use std::io;

use crate::poll_exit_after_pipes::poll_exit_after_pipes;

#[derive(Clone, Copy, Debug, PartialEq)]
enum Answer {
    Exited(i32),
    Running,
    Fails,
}

#[test]
fn try_wait_is_asked_only_once_the_pipes_are_done() {
    // (case, pipes done, what try_wait gives, expected answer, expected try_wait calls)
    let rows = [
        ("pipes not done", false, Answer::Exited(3), Answer::Running, 0),
        ("done, exited", true, Answer::Exited(3), Answer::Exited(3), 1),
        ("done, running", true, Answer::Running, Answer::Running, 1),
        ("done, try_wait fails", true, Answer::Fails, Answer::Fails, 1),
    ];
    for (case, done, given, expected, expected_calls) in rows {
        let calls = Cell::new(0);
        let got = poll_exit_after_pipes(
            || done,
            || {
                calls.set(calls.get() + 1);
                match given {
                    Answer::Exited(code) => Ok(Some(code)),
                    Answer::Running => Ok(None),
                    Answer::Fails => Err(io::Error::other("try_wait failed")),
                }
            },
        );
        let got = match got {
            Ok(Some(code)) => Answer::Exited(code),
            Ok(None) => Answer::Running,
            Err(e) => {
                assert_eq!(e.to_string(), "try_wait failed", "{case}");
                Answer::Fails
            }
        };
        assert_eq!(got, expected, "{case}");
        assert_eq!(calls.get(), expected_calls, "{case}: try_wait calls");
    }
}
