// codechi:test zut
use crate::call_store::fixture::with_reads;

#[test]
fn host_triple() {
    let internal = "cargo: the host comes from a root's rustc -vV, asked before any build; no root has answered it";
    for (name, set, expected) in [
        ("no root answered", None, Err(internal)),
        ("a root answered", Some("aarch64-apple-darwin"), Ok("aarch64-apple-darwin")),
    ] {
        with_reads(Ok(None), |runner| {
            *runner.host.lock().unwrap() = set.map(String::from);
            let actual = runner.host_triple().map_err(|failure| {
                let cjin_runner::StepFault::Tool(met) = failure else { panic!("{failure:?}") };
                assert_eq!(met.fault, cjin_cases::ToolFault::new("internal", "the tests run by their own tool, without Jin"));
                met.cause
            });
            assert_eq!(actual.as_deref().map_err(String::as_str), expected, "{name}");
        });
    }
}
