// codechi:test rit
#[path = "python/fixture.rs"]
mod fixture;

use cjin_cases::{TestCase, TestKind};
use cjin_rows::WT;
use cjin_runner::{Chain, Runner};

#[test]
fn chain() {
    fixture::fixture("cargo", &["Cargo.toml", "crates/a/Cargo.toml", ".cargo/config.toml"], |ctx| {
        let top = ctx.evaluator.top();
        std::fs::create_dir_all(top.join("crates/a")).unwrap();
        std::fs::create_dir_all(top.join(".cargo")).unwrap();
        std::fs::write(top.join("Cargo.toml"), "[workspace]\n").unwrap();
        std::fs::write(top.join("crates/a/Cargo.toml"), "[package]\nname = \"a\"\n").unwrap();
        std::fs::write(top.join(".cargo/config.toml"), "[build]\n").unwrap();

        let cargo_case = TestCase::parse("r:crates/a/unit/a::t", ctx.config.runner("r").unwrap()).unwrap();
        let pytest_case = TestCase {
            id: "r:x.py::t".into(),
            runner: "r".into(),
            kind: TestKind::Pytest { node: "x.py::t".into() },
        };
        let cargo = cjin_runner_cargo::Cargo::new(ctx);
        let swift = cjin_runner_swift::Swift::new(ctx, None, 1);
        let pytest = cjin_runner_pytest::Pytest::new(ctx);
        let fake = runner_fake::Fake::default();
        let cases: [(&str, &dyn Runner, &TestCase, Chain); 5] = [
            ("cargo", &cargo, &cargo_case, Chain::Rows(vec![
                ctx.evaluator.now(WT, "crates/a/Cargo.toml"),
                ctx.evaluator.now(WT, "crates/Cargo.toml"),
                ctx.evaluator.now(WT, "Cargo.toml"),
                ctx.evaluator.now(WT, ".cargo/config.toml"),
                ctx.evaluator.now(WT, ".cargo/config"),
            ])),
            ("cargo with pytest case", &cargo, &pytest_case, Chain::CannotTell),
            ("swift", &swift, &cargo_case, Chain::NoChain),
            ("pytest", &pytest, &cargo_case, Chain::NoChain),
            ("fake", &fake, &cargo_case, Chain::NoChain),
        ];
        for (label, runner, case, expected) in cases {
            assert_eq!(runner.chain(case), expected, "{label}");
        }
    });
}
