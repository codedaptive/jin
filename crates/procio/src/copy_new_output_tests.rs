use std::io::{self, Cursor, Write};

use crate::copy_new_output::copy_new_output;

/// A writer whose every write and flush fails, as a closed stderr would.
struct Closed;

impl Write for Closed {
    fn write(&mut self, _: &[u8]) -> io::Result<usize> {
        Err(io::Error::from(io::ErrorKind::BrokenPipe))
    }
    fn flush(&mut self) -> io::Result<()> {
        Err(io::Error::from(io::ErrorKind::BrokenPipe))
    }
}

/// One case: its name, the log, the offset to copy from, the expected copy and the expected offset.
type Row = (&'static str, &'static [u8], u64, &'static [u8], u64);

#[test]
fn copies_from_the_offset_to_the_end_and_returns_where_it_stopped() {
    let rows: [Row; 3] = [
        ("from 0 copies everything", b"hello world", 0, b"hello world", 11),
        ("from the middle copies the rest", b"hello world", 6, b"world", 11),
        ("from the end copies nothing", b"hello world", 11, b"", 11),
    ];
    for (case, log, from, want, want_at) in rows {
        let mut out = Vec::new();
        let at = copy_new_output(&mut Cursor::new(log.to_vec()), from, &mut out);
        assert_eq!((out.as_slice(), at), (want, want_at), "{case}");
    }

    let mut log = Cursor::new(b"first ".to_vec());
    let mut out = Vec::new();
    let at = copy_new_output(&mut log, 0, &mut out);
    log.get_mut().extend_from_slice(b"second");
    let mut more = Vec::new();
    assert_eq!(
        (at, copy_new_output(&mut log, at, &mut more), more.as_slice()),
        (6, 12, b"second".as_slice()),
        "a second call copies only the appended bytes"
    );

    assert_eq!(
        copy_new_output(&mut Cursor::new(b"lost copy".to_vec()), 2, &mut Closed),
        9,
        "a failing writer still advances the offset"
    );

    let big: Vec<u8> = (0..20000u32).map(|i| (i % 251) as u8).collect();
    let mut out = Vec::new();
    assert_eq!(copy_new_output(&mut Cursor::new(big.clone()), 0, &mut out), 20000, "more than one chunk: offset");
    assert!(out == big, "more than one chunk arrives whole and in order");
}
