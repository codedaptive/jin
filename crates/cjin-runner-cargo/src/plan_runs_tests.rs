// codechi:test zut
use super::fixed_size;

#[test]
fn fixed_size_counts_environment_only_for_shared_limits() {
    let runner = &[("A".into(), "1".into())][..];
    let inherited = &[("HOME".into(), "/tmp".into())][..];
    for (name, env, parent, counts_env, expected) in [
        ("program only", &[][..], &[][..], true, 39),
        ("runner environment", runner, &[][..], true, 51),
        ("both environments", runner, inherited, true, 69),
        ("command line only", runner, inherited, false, 39),
    ] {
        assert_eq!(fixed_size("cargo", env, parent, counts_env), expected, "{name}");
    }
}
