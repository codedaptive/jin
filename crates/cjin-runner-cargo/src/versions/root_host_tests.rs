// codechi:test zut
use crate::call_store::fixture::with_reads;
use crate::versions::RootAnswers;
use cjin_runner::{RunFault::{Failed, Stopped}, StopKind::Bound};

#[test]
fn root_host() {
    let no_host = "rustc: rustc -vV: printed no host: line";
    let full = "rustc 1.83.0\nhost: aarch64-apple-darwin\nrelease: 1.83.0";
    with_reads(Ok(None), |runner| {
        for (root, rustc, expected, host) in [
            ("a", Err(Failed("unavailable".into())), Err(Failed("unavailable".into())), None),
            ("b", Ok("rustc 1.83.0\nrelease: 1.83.0"), Err(Failed(no_host.into())), None),
            ("stopped", Err(Stopped(Bound, "cut".into())), Err(Stopped(Bound, "cut".into())), None),
            ("c", Ok(full), Ok("aarch64-apple-darwin"), Some("aarch64-apple-darwin")),
        ] {
            let rustc = Some(rustc.map(String::from).map_err(Into::into));
            runner.versions.lock().unwrap().insert(root.into(), RootAnswers { rustc, cargo: None });
            let actual = runner.root_host(root, "listing-timeout");
            if root == "b" {
                let Err(cjin_runner::StepFault::Tool(met)) = actual else { panic!("{actual:?}") };
                assert_eq!(met.cause, no_host);
                assert_eq!(met.fault, cjin_cases::ToolFault::new("tool-failed", "rustc -vV run by hand until it answers, then the same command"));
            } else {
                assert_eq!(actual, expected.map(String::from).map_err(Into::into), "{root}");
            }
            assert_eq!(runner.host.lock().unwrap().as_deref(), host, "{root}");
        }
    });
}
