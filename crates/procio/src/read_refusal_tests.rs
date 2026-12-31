// codechi:test zut
use std::collections::VecDeque;
use std::io::{self, ErrorKind, Read};

use crate::read_refusal::read_refusal;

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

type Row = (&'static str, Vec<io::Result<usize>>, Result<bool, ErrorKind>);

#[test]
fn read_refusal_reports_a_read_failure_and_leaves_the_child() {
    let rows: [Row; 5] = [
        ("end of file", vec![Ok(0)], Ok(false)),
        ("one byte", vec![Ok(1)], Ok(true)),
        ("interrupted then end of file", vec![Err(ErrorKind::Interrupted.into()), Ok(0)], Ok(false)),
        ("read failure", vec![Err(ErrorKind::BrokenPipe.into())], Err(ErrorKind::BrokenPipe)),
        (
            "interrupted then read failure",
            vec![Err(ErrorKind::Interrupted.into()), Err(ErrorKind::InvalidData.into())],
            Err(ErrorKind::InvalidData),
        ),
    ];
    for (name, reads, expected) in rows {
        let result = read_refusal(&mut Reads(reads.into()));
        assert_eq!(result.map_err(|error| error.kind()), expected, "{name}");
    }
}
