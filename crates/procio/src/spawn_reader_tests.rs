// codechi:test zut
use std::io::{self, Cursor, Read};
use std::sync::mpsc;

use crate::spawn_reader::spawn_reader;

struct Failing(bool);

impl Read for Failing {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.0 {
            return Err(io::Error::other("read failed"));
        }
        self.0 = true;
        buf[..5].copy_from_slice(b"first");
        Ok(5)
    }
}

struct Blocking {
    first: bool,
    taken: mpsc::Sender<()>,
    release: mpsc::Receiver<()>,
}

impl Read for Blocking {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        if self.first {
            self.first = false;
            buf[..5].copy_from_slice(b"chunk");
            return Ok(5);
        }
        self.taken.send(()).unwrap();
        let _ = self.release.recv();
        Ok(0)
    }
}

#[test]
fn reads_everything() {
    let (handle, bytes) = spawn_reader(Cursor::new(b"one\ntwo\n".to_vec()));
    handle.join().unwrap().unwrap();
    assert_eq!(*bytes.lock().unwrap(), b"one\ntwo\n");
}

#[test]
fn reads_past_a_pipe_buffer() {
    let input: Vec<u8> = (0..200_000u32).map(|i| (i % 251) as u8).collect();
    let (handle, bytes) = spawn_reader(Cursor::new(input.clone()));
    handle.join().unwrap().unwrap();
    let bytes = bytes.lock().unwrap();
    assert_eq!(bytes.len(), 200_000);
    assert_eq!(*bytes, input);
}

#[test]
fn an_empty_reader_gives_no_bytes() {
    let (handle, bytes) = spawn_reader(Cursor::new(Vec::new()));
    handle.join().unwrap().unwrap();
    assert_eq!(*bytes.lock().unwrap(), b"");
}

#[test]
fn a_read_error_is_returned() {
    let (handle, bytes) = spawn_reader(Failing(false));
    let err = handle.join().unwrap().unwrap_err();
    assert_eq!(err.to_string(), "read failed");
    assert_eq!(*bytes.lock().unwrap(), b"first");
}

#[test]
fn bytes_are_available_while_the_reader_is_blocked() {
    let (taken_tx, taken_rx) = mpsc::channel();
    let (release_tx, release_rx) = mpsc::channel();
    let (handle, bytes) = spawn_reader(Blocking { first: true, taken: taken_tx, release: release_rx });
    taken_rx.recv().unwrap();
    assert_eq!(*bytes.lock().unwrap(), b"chunk");
    assert!(!handle.is_finished());
    drop(release_tx);
    handle.join().unwrap().unwrap();
}
