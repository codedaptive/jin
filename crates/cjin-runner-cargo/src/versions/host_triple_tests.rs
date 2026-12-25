// codechi:test zut
use crate::call_store::fixture::with_reads;

#[test]
fn host_triple() {
    let internal = "4:cargo: the host comes from a root's rustc -vV, asked before any build; no root has answered it\n\
        tool fault: internal; slower path: the tests run by their own tool, without Jin";
    for (name, set, expected) in [
        ("no root answered", None, Err(internal)),
        ("a root answered", Some("aarch64-apple-darwin"), Ok("aarch64-apple-darwin")),
    ] {
        with_reads(Ok(None), |runner| {
            *runner.host.lock().unwrap() = set.map(String::from);
            assert_eq!(runner.host_triple(), expected.map(String::from).map_err(String::from), "{name}");
        });
    }
}
