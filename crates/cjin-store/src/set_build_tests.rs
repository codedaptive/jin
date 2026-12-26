// codechi:test zut
use super::set_build;

#[test]
fn only_a_set_with_no_runner_names_its_cjin_build() {
    let rustc = ("rustc", "1.90.0");
    let cjin = ("cjin", "build-7");
    for (name, runner, tools, expected) in [
        ("no runner, cjin pair", "", vec![rustc, cjin], Some("build-7")),
        ("no runner, no cjin pair", "", vec![rustc], None),
        ("runner, cjin pair", "cargo", vec![rustc, cjin], None),
        ("no runner, no tools", "", vec![], None),
    ] {
        let tools: Vec<_> = tools.into_iter().map(|(tool, version)| (tool.to_string(), version.to_string())).collect();
        assert_eq!(set_build(runner, &tools).as_deref(), expected, "{name}");
    }
}
