// codechi:test zit
//! A parent can reap a child before the next child even starts.
use super::*;

#[test]
fn a_hundred_short_children_keep_every_read_and_start() {
    let logs = TempDir::new();
    let dir = logs.0.canonicalize().unwrap();
    let mut cmd = helper_cmd("burst");
    cmd.env.push(("BURST_DIR".into(), dir.clone().into()));
    for i in 0..100 {
        fs::write(dir.join(i.to_string()), "input").unwrap();
    }
    let run = run_traced(&spec(cmd, &logs), &CleanRun::default());
    let output = fs::read_to_string(logs.path("output.log")).unwrap();
    assert_eq!(run.report.outcome, Outcome::Exited { code: 0 }, "{output}");
    for i in (0..100).filter(|i| i % 4 != 0) {
        assert!(run.read.contains(&dir.join(i.to_string())), "lost read from child {i}");
    }
    // Only the parked children can be killed before publishing their start.
    assert!(run.unseen.iter().all(|u| u.why == UnseenWhy::NotInjected && u.program == env::current_exe().unwrap()),
        "{:?}", run.unseen);
}

/// Kill one child immediately and let the others read a unique file before exiting.
pub(super) fn burst() {
    let dir = std::path::PathBuf::from(env::var_os("BURST_DIR").unwrap());
    if let Ok(index) = env::var("BURST_CHILD") {
        fs::read(dir.join(&index)).unwrap();
        match index.parse::<usize>().unwrap() % 4 {
            1 => panic!("intentional child panic"),
            2 => {
                // SAFETY: only this child is signalled.
                unsafe { libc::raise(libc::SIGKILL) };
            }
            _ => {}
        }
        return;
    }
    for i in 0..100 {
        let mut child = Command::new(env::current_exe().unwrap())
            .args(HELPER_ARGS)
            .env("BURST_CHILD", i.to_string())
            .env("JIN_TRACE_HELPER_ROLE", if i % 4 == 0 { "park" } else { "burst" })
            .spawn().unwrap();
        if i % 4 == 0 {
            child.kill().unwrap();
        }
        let status = child.wait().unwrap();
        match i % 4 {
            0 | 2 => assert_eq!(status.signal(), Some(libc::SIGKILL)),
            1 => assert_eq!(status.code(), Some(101)),
            _ => assert!(status.success()),
        }
    }
}

#[test]
fn only_a_start_still_missing_at_collection_is_unannounced() {
    let logs = TempDir::new();
    let run = run_traced(&spec(helper_cmd("announcements"), &logs), &CleanRun::default());
    assert_eq!(run.report.outcome, Outcome::Exited { code: 0 });
    assert!(run.read.contains(std::path::Path::new("/work/late")));
    assert_eq!(run.unseen, [procio::Unseen { program: "/work/early".into(), why: UnseenWhy::NotInjected }]);
}

/// Only the start record names the actual image. The parent requested a different path.
#[test]
fn a_child_start_alone_registers_its_actual_executable_as_an_open() {
    let logs = TempDir::new();
    let run = run_traced(&spec(helper_cmd("image"), &logs), &CleanRun::default());
    assert_eq!(run.report.outcome, Outcome::Exited { code: 0 });
    assert!(run.unseen.is_empty(), "{:?}", run.unseen);
    let image = std::path::Path::new("/work/actual-image");
    assert!(run.read.contains(image));
    assert_eq!(run.kinds.get(image), Some(&procio::ReadKind::Open));
}

pub(super) fn image() {
    let folder = reports();
    fs::write(folder.join("0"), b"S1\0/root\0X900002\0/work/requested\0\0").unwrap();
    fs::write(folder.join("900002"), b"S0\0/work/actual-image\0").unwrap();
}

/// The first launch never announces. The second publishes after the parent's bounded wait.
pub(super) fn announcements() {
    let folder = reports();
    fs::write(folder.join("0"), b"S1\0/root\0X900000\0/work/early\0\0N900000\0X900001\0/work/late\0\0N900001\0").unwrap();
    fs::write(folder.join("900001"), b"S0\0/work/late\0").unwrap();
}
