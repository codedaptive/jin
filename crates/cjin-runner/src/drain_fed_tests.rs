use super::drain_fed_with;
use crate::Pipes;
use std::sync::mpsc;
use std::thread;

fn pipes() -> Pipes {
    Pipes::merged(std::io::Cursor::new(b"output"), None)
}

#[test]
fn writer_still_running_at_grace_end_is_not_all_read() {
    let (release, wait) = mpsc::channel();
    let writer = thread::spawn(move || {
        wait.recv().expect("writer release");
        Ok(())
    });
    let fed = drain_fed_with(pipes(), Some(writer), true, |_| {});
    assert!(!fed.all_read);
    release.send(()).expect("writer release receiver");
}

#[test]
fn writer_error_depends_on_exit_status() {
    for exited_ok in [true, false] {
        let (release, wait) = mpsc::channel();
        let writer = thread::spawn(move || {
            wait.recv().expect("writer release");
            Err(std::io::Error::other("write failed"))
        });
        let fed = drain_fed_with(pipes(), Some(writer), exited_ok, |done| {
            release.send(()).expect("writer release receiver");
            while !done() {
                thread::yield_now();
            }
        });
        assert_eq!(fed.all_read, !exited_ok);
    }
}

#[test]
fn writer_success_and_no_writer_are_all_read() {
    let (release, wait) = mpsc::channel();
    let writer = thread::spawn(move || {
        wait.recv().expect("writer release");
        Ok::<(), std::io::Error>(())
    });
    let fed = drain_fed_with(pipes(), Some(writer), true, |done| {
        release.send(()).expect("writer release receiver");
        while !done() {
            thread::yield_now();
        }
    });
    assert!(fed.all_read);

    let fed = drain_fed_with(pipes(), None, true, |_| {});
    assert!(fed.all_read);
}

#[test]
fn one_wait_includes_readers_and_writer() {
    let (release, wait) = mpsc::channel();
    let writer = thread::spawn(move || {
        wait.recv().expect("writer release");
        Ok::<(), std::io::Error>(())
    });
    let mut calls = 0;
    let fed = drain_fed_with(Pipes::none(), Some(writer), true, |done| {
        assert!(!done());
        calls += 1;
        release.send(()).expect("writer release receiver");
        while !done() {
            thread::yield_now();
        }
    });
    assert_eq!(calls, 1);
    assert!(fed.all_read);
}

