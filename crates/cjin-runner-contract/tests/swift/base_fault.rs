// codechi:test zit
use super::*;
use std::collections::BTreeSet;

#[test]
fn a_base_git_cannot_resolve_is_the_git_tool_fault() {
    fixture("swift", &["sample/Package.swift"], |ctx| {
        fs::write(ctx.evaluator.top().join("sample/Package.swift"), "// swift-tools-version:5.9\n").unwrap();
        let config = ctx.config.runners[0].clone();
        let ting = ting();
        let visible = BTreeSet::from(["sample/Package.swift".to_string()]);
        let runner = Swift::new(ctx, &visible, Some(&ting), 1).with_base(Some("HEAD".into()));
        let Err(ListingError::Fatal(fault)) = runner.list(&config, "sample") else {
            panic!("a base git cannot resolve was not the git tool fault")
        };
        assert!(fault.starts_with("4:git rev-parse"), "{fault}");
    });
}
