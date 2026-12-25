// codechi:test zit
use super::build_env;

#[test]
#[cfg(target_os = "macos")]
fn a_build_marks_only_its_build_tools_as_system_tools() {
    let marker: Vec<_> =
        crate::call_store::fixture::with_reads(Ok(None), |runner| {
            *runner.host.lock().unwrap() = Some("aarch64-apple-darwin".into());
            build_env(runner)
        }).unwrap().into_iter().filter(|(name, _)| name == "JIN_SYSTEM_TOOLS").map(|(_, value)| value).collect();
    assert_eq!(marker, ["ld:ld64:xcrun:ar:ranlib:libtool:strip:dsymutil:codesign"]);
}
