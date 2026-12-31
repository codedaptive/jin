// codechi:test zut
use super::toolchain_env::toolchain_env;

type Row = (bool, &'static [(&'static str, &'static str)], [&'static str; 2]);

#[test]
fn toolchain_env_keeps_the_callers_homes_or_defaults_under_the_users_home() {
    let rows: [Row; 12] = [
        (false, &[("HOME", "/u/bob")], ["/u/bob/.cargo", "/u/bob/.rustup"]),
        (false, &[("HOME", "/u/bob"), ("CARGO_HOME", "/opt/cargo")], ["/opt/cargo", "/u/bob/.rustup"]),
        (false, &[("HOME", "/u/bob"), ("RUSTUP_HOME", "/opt/rustup")], ["/u/bob/.cargo", "/opt/rustup"]),
        (false, &[("CARGO_HOME", "/c"), ("RUSTUP_HOME", "/r")], ["/c", "/r"]),
        (false, &[], ["/.cargo", "/.rustup"]),
        (false, &[("USERPROFILE", r"C:\Users\bob"), ("HOME", "/u/bob")], ["/u/bob/.cargo", "/u/bob/.rustup"]),
        (true, &[("USERPROFILE", r"C:\Users\bob")], [r"C:\Users\bob\.cargo", r"C:\Users\bob\.rustup"]),
        (true, &[("USERPROFILE", r"C:\Users\bob"), ("HOME", "/home/x")], [r"C:\Users\bob\.cargo", r"C:\Users\bob\.rustup"]),
        (true, &[("HOME", r"C:\h")], [r"\.cargo", r"\.rustup"]),
        (true, &[("USERPROFILE", r"C:\Users\bob"), ("CARGO_HOME", r"D:\c")], [r"D:\c", r"C:\Users\bob\.rustup"]),
        (true, &[("USERPROFILE", r"C:\Users\bob"), ("RUSTUP_HOME", r"D:\r")], [r"C:\Users\bob\.cargo", r"D:\r"]),
        (true, &[], [r"\.cargo", r"\.rustup"]),
    ];
    for (windows, vars, [cargo, rustup]) in rows {
        let lookup = |key: &str| vars.iter().find(|(name, _)| *name == key).map(|(_, value)| value.to_string());
        let expected = [("CARGO_HOME".to_string(), cargo.to_string()), ("RUSTUP_HOME".to_string(), rustup.to_string())];
        assert_eq!(toolchain_env(windows, lookup), expected, "windows={windows} {vars:?}");
    }
}
