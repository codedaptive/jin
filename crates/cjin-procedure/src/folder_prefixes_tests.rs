// codechi:test zut
use crate::folder_prefixes::folder_prefixes;
use cjin_cases::RunnerConfig;

#[test]
fn swift_folder_prefixes_stop_at_the_runner_root() {
    for (label, kind, root, file, expected) in [
        ("nested target", "swift", "loose", "loose/Tests/LooseTests/Cart.swift",
            vec!["sw:loose/::", "sw:loose/Tests/::", "sw:loose/Tests/LooseTests/::"]),
        ("outside root", "swift", "loose", "looser/Tests/Cart.swift", vec![]),
        ("other runner", "cargo", "loose", "loose/tests/cart.rs", vec![]),
        ("direct child", "swift", "packages/loose", "packages/loose/Cart.swift", vec!["sw:packages/loose/::"]),
        ("repository root", "swift", "", "Tests/Cart.swift", vec!["sw:Tests/::"]),
    ] {
        let runner = RunnerConfig { name: "sw".into(), kind: kind.into(), roots: vec![root.into()], program: None };
        let file = file.to_string();
        assert_eq!(folder_prefixes(&[runner], &[&file, &file]), expected, "{label}");
    }
}
