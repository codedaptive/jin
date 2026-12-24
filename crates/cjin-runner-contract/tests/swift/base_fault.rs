// codechi:test zit
use super::*;

#[test]
fn a_base_git_cannot_resolve_is_the_git_tool_fault() {
    fixture("swift", &["sample/Package.swift"], |ctx| {
        fs::write(ctx.evaluator.top().join("sample/Package.swift"), "// swift-tools-version:5.9\n").unwrap();
        tracer_fake::settle(ctx.evaluator.top(), Some(ctx.state));
        let config = ctx.config.runners[0].clone();
        let ting = ting();
        let runner = Swift::new(ctx, Some(&ting), 1).with_base(Some("HEAD".into()));
        let Err(ListingError::Fatal(fault)) = runner.list(&config, "sample") else {
            panic!("a base git cannot resolve was not the git tool fault")
        };
        assert!(fault.starts_with("4:git rev-parse"), "{fault}");
        assert!(fault.contains("tool fault: git; slower path: the same command once git answers"), "{fault}");
    });
}
