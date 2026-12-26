// codechi:test zut
use crate::call_store::fixture::with_reads;
use crate::versions::RootAnswers;
use cjin_runner::{RunFault::{Failed, Stopped}, StopKind::Bound};

#[test]
fn root_host() {
    let no_host = "4:rustc: rustc -vV: printed no host: line\n\
        tool fault: tool-failed; slower path: rustc -vV run by hand until it answers, then the same command";
    let full = "rustc 1.83.0\nhost: aarch64-apple-darwin\nrelease: 1.83.0";
    with_reads(Ok(None), |runner| {
        for (root, rustc, expected, host) in [
            ("a", Err(Failed("unavailable".into())), Err(Failed("unavailable".into())), None),
            ("b", Ok("rustc 1.83.0\nrelease: 1.83.0"), Err(Failed(no_host.into())), None),
            ("stopped", Err(Stopped(Bound, "cut".into())), Err(Stopped(Bound, "cut".into())), None),
            ("c", Ok(full), Ok("aarch64-apple-darwin"), Some("aarch64-apple-darwin")),
        ] {
            let rustc = Some(rustc.map(String::from));
            runner.versions.lock().unwrap().insert(root.into(), RootAnswers { rustc, cargo: None });
            assert_eq!(runner.root_host(root, "listing-timeout"), expected.map(String::from), "{root}");
            assert_eq!(runner.host.lock().unwrap().as_deref(), host, "{root}");
        }
    });
}
