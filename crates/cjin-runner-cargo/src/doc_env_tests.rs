use super::doc_env::doc_env;

#[test]
fn doc_env_inherits_only_set_keys_without_overriding_the_build() {
    for (keep, expected) in [
        (vec!["CARGO_TARGET_DIR", "SDKROOT"], vec![("CARGO_TARGET_DIR", "jin")]),
        (vec!["RUSTFLAGS", "RUSTFLAGS"], vec![("CARGO_TARGET_DIR", "jin"), ("RUSTFLAGS", "-g")]),
    ] {
        let keys = keep.iter().copied().map(String::from).collect::<Vec<_>>();
        let env = doc_env(vec![("CARGO_TARGET_DIR".into(), "jin".into())], &keys, |key| match key {
            "CARGO_TARGET_DIR" => Some("caller".into()),
            "RUSTFLAGS" => Some("-g".into()),
            _ => None,
        });
        assert_eq!(env.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect::<Vec<_>>(), expected, "{keep:?}");
    }
}
