// codechi:test zut
use std::cell::RefCell;
use std::collections::VecDeque;
use std::io::{self, ErrorKind, Read};

use crate::read_refusal::read_refusal;
use crate::reap::Reap;

struct Reads(VecDeque<io::Result<usize>>);

impl Read for Reads {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let next = self.0.pop_front().expect("a read past the scripted ones");
        if let Ok(n) = next {
            buf[..n].fill(1);
        }
        next
    }
}

type Row = (&'static str, Vec<io::Result<usize>>, Result<bool, ErrorKind>, &'static [&'static str]);

struct Child<'a>(&'a RefCell<Vec<&'static str>>);

impl Reap for Child<'_> {
    fn kill(&mut self) {
        self.0.borrow_mut().push("kill");
    }

    fn wait(&mut self) {
        self.0.borrow_mut().push("wait");
    }
}

#[test]
fn read_refusal_reaps_and_reports_only_a_read_failure() {
    let rows: [Row; 5] = [
        ("end of file", vec![Ok(0)], Ok(false), &[]),
        ("one byte", vec![Ok(1)], Ok(true), &[]),
        ("interrupted then end of file", vec![Err(ErrorKind::Interrupted.into()), Ok(0)], Ok(false), &[]),
        (
            "read failure",
            vec![Err(ErrorKind::BrokenPipe.into())],
            Err(ErrorKind::BrokenPipe),
            &["kill", "wait", "run ended"],
        ),
        (
            "interrupted then read failure",
            vec![Err(ErrorKind::Interrupted.into()), Err(ErrorKind::InvalidData.into())],
            Err(ErrorKind::InvalidData),
            &["kill", "wait", "run ended"],
        ),
    ];
    for (name, reads, expected, events) in rows {
        let seen = RefCell::new(Vec::new());
        let result = read_refusal(&mut Reads(reads.into()), &mut Child(&seen), || seen.borrow_mut().push("run ended"));
        assert_eq!(result.map_err(|error| error.kind()), expected, "{name}");
        assert_eq!(seen.into_inner(), events, "{name}");
    }
}
