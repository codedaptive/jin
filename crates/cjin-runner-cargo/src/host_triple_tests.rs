use crate::call_store::fixture::with_reads;

#[test]
fn cargo_reuses_only_successful_host_probe() {
    with_reads(Ok(None), |runner| {
        assert!(runner.cached_host(|| Err("no host".into())).is_err());
        runner.cached_host(|| Ok("aarch64-apple-darwin".into())).unwrap();
        assert_eq!(runner.cached_host(|| panic!("second rustc -vV")).unwrap(), "aarch64-apple-darwin");
    });
}
