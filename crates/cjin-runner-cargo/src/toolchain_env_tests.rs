// codechi:test zut
use super::toolchain_env::toolchain_env;

type Row = (&'static [(&'static str, &'static str)], [&'static str; 2]);

#[test]
fn toolchain_env_keeps_the_callers_homes_or_defaults_under_home() {
    let rows: [Row; 5] = [
        (&[("HOME", "/u/bob")], ["/u/bob/.cargo", "/u/bob/.rustup"]),
        (&[("HOME", "/u/bob"), ("CARGO_HOME", "/opt/cargo")], ["/opt/cargo", "/u/bob/.rustup"]),
        (&[("HOME", "/u/bob"), ("RUSTUP_HOME", "/opt/rustup")], ["/u/bob/.cargo", "/opt/rustup"]),
        (&[("CARGO_HOME", "/c"), ("RUSTUP_HOME", "/r")], ["/c", "/r"]),
        (&[], ["/.cargo", "/.rustup"]),
    ];
    for (vars, [cargo, rustup]) in rows {
        let lookup = |key: &str| vars.iter().find(|(name, _)| *name == key).map(|(_, value)| value.to_string());
        let expected = [("CARGO_HOME".to_string(), cargo.to_string()), ("RUSTUP_HOME".to_string(), rustup.to_string())];
        assert_eq!(toolchain_env(lookup), expected, "{vars:?}");
    }
}
