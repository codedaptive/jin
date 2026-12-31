// codechi:test zit
#![cfg(unix)]

use std::process::{Child, Command};
use std::thread;
use std::time::{Duration, Instant, SystemTime};

struct ChildGuard(Child);

impl Drop for ChildGuard {
    fn drop(&mut self) {
        let _ = self.0.kill();
        let _ = self.0.wait();
    }
}

#[test]
fn read_live_process_tracks_birth_parent_and_zombie() {
    let before = SystemTime::now();
    let mut child = ChildGuard(Command::new("sleep").arg("30").spawn().unwrap());
    let pid = child.0.id();
    let first = procio::read_live_process(pid).unwrap();
    assert_eq!(first.parent, std::process::id());
    assert_eq!(procio::read_live_process(pid).unwrap().born, first.born);
    assert!(first.born >= before - Duration::from_secs(2));
    assert!(first.born <= SystemTime::now());

    child.0.kill().unwrap();
    let deadline = Instant::now() + Duration::from_secs(5);
    let gone = loop {
        if procio::read_live_process(pid).is_none() {
            break true;
        }
        if Instant::now() >= deadline {
            break false;
        }
        thread::sleep(Duration::from_millis(20));
    };
    assert!(gone, "unreaped child is still reported live");
    child.0.wait().unwrap();
    assert!(procio::read_live_process(pid).is_none());
}
