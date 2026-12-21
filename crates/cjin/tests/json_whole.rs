// codechi:test zit
#![cfg(unix)]

#[path = "support/cjin_under_test.rs"]
mod cjin_under_test;
#[path = "support/repository.rs"]
mod repository;
#[path = "support/scratch_ting.rs"]
mod scratch_ting;

use cjin_under_test::cjin_under_test;
use repository::repository;
use scratch_ting::ScratchTing;
use std::io::Read;
use std::os::fd::OwnedFd;
use std::os::unix::net::UnixStream;
use std::process::Stdio;
use std::time::Duration;

#[test]
fn json_answer_is_whole_with_nonblocking_slow_reader() {
    let levels: Vec<String> = (0..3000).map(|n| format!("l{n:05}abcdefghijklmnopqrstuvwx")).collect();
    let dir = repository(&levels);
    let ting = ScratchTing::new();
    let (mut reader, writer) = UnixStream::pair().unwrap();
    writer.set_nonblocking(true).unwrap();
    let mut command = cjin_under_test(&ting.cjin());
    command.current_dir(dir.path()).args(["prove", "--level", "nope", "--json"])
        .stdout(Stdio::from(OwnedFd::from(writer))).stderr(Stdio::piped());
    let child = command.spawn().unwrap();
    drop(command);
    let mut stdout = Vec::new();
    let mut buffer = [0u8; 512];
    loop {
        let count = reader.read(&mut buffer).unwrap();
        if count == 0 { break; }
        stdout.extend_from_slice(&buffer[..count]);
        std::thread::sleep(Duration::from_millis(2));
    }
    let output = child.wait_with_output().unwrap();
    let document: Result<serde_json::Value, _> = serde_json::from_slice(&stdout);
    assert!(document.is_ok(), "incomplete JSON: {:?}; {} bytes; status {}; stderr {}",
        document.as_ref().err(), stdout.len(), output.status, String::from_utf8_lossy(&output.stderr));
    assert!(stdout.len() > 32768, "answer was only {} bytes", stdout.len());
    assert_ne!(output.status.code(), Some(101));
    assert!(!String::from_utf8_lossy(&output.stderr).contains("panicked"));
    let document = document.unwrap();
    let refusal = document["refusal"].as_str().unwrap();
    for level in levels {
        assert!(refusal.contains(&level), "refusal is missing {level}");
    }
}
