// codechi:test zut
use crate::call_store::fixture::with_reads;

#[test]
fn cargo_reuses_only_successful_host_probe() {
    with_reads(Ok(None), |runner| {
        assert_eq!(runner.cached_host(|| Err("no host".into())), Err("no host".to_string()));
        assert_eq!(runner.cached_host(|| Ok("aarch64-apple-darwin".into())), Ok("aarch64-apple-darwin".to_string()));
        assert_eq!(runner.cached_host(|| panic!("second rustc -vV")), Ok("aarch64-apple-darwin".to_string()));
    });
}
