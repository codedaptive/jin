use super::{fixture, swift::fake, Execution, Runner, TestCase};
use cjin_runner_cargo::Cargo;
use cjin_runner_pytest::Pytest;
use cjin_runner_swift::Swift;
use cjin_ting::{Declaration, Passage, Reach, TestFile, Ting, TingError};
use std::collections::BTreeMap;
use std::fs;
use std::sync::atomic::{AtomicUsize, Ordering::Relaxed};

const A: &str = "sample/Tests/CoreTests/A.swift";
const B: &str = "sample/Tests/CoreTests/B.swift";
const ROWS: [(&str, &str); 3] = [("testTwo", B), ("testOne", A), ("testThree", A)];

#[derive(Default)]
struct Counting(AtomicUsize);

impl Ting for Counting {
    fn test_files(&self) -> Result<Vec<TestFile>, TingError> { unreachable!() }
    fn reach(&self, _: &[String]) -> Result<Reach, TingError> { unreachable!() }
    fn passage(&self, _: &str, _: &[String]) -> Result<Passage, TingError> { unreachable!() }
    fn declared_all(&self, names: &[String], under: &str) -> Result<BTreeMap<String, Vec<Declaration>>, TingError> {
        self.0.fetch_add(1, Relaxed);
        assert_eq!(under, "sample/Tests/CoreTests");
        Ok(ROWS.into_iter().filter(|(name, _)| names.iter().any(|n| n == name)).map(|(name, path)| {
            (name.into(), vec![Declaration { path: path.into(), qualified: format!("Other::{name}") }])
        }).collect())
    }
}

fn package(check: impl FnOnce(Execution, [&TestCase; 3])) {
    fixture("swift", &[], |ctx| {
        let top = ctx.evaluator.top();
        let visible = fake::tree(top, &[("sample/Package.swift", ""), (A, ""), (B, "")]);
        let answer = fake::Answer {
            root: "sample",
            described: Some(r#"{"dependencies":[],"products":[],"targets":[{"name":"CoreTests","c99name":"CoreTests",
                "type":"test","path":"Tests/CoreTests","sources":["A.swift","B.swift"]}]}"#.into()),
            dumped: Some(r#"{"dependencies":[],"products":[],"targets":[{"name":"CoreTests","type":"test",
                "path":null,"exclude":[],"dependencies":[]}]}"#.into()),
        };
        let (program, _) = fake::driver(top, &[answer], "", "");
        let (runner, config) = fake::config(&["sample"], &program);
        let cases = ROWS.map(|(name, _)| TestCase::parse(
            &format!("r:sample/Tests/CoreTests/::CoreTests.PriceTests/{name}"), &runner,
        ).unwrap());
        check(Execution { config: &config, tracked: &visible, ..ctx }, cases.each_ref());
    });
}

fn compare(batch: &dyn Runner, fresh: &dyn Runner, cases: &[&TestCase]) -> Vec<Option<String>> {
    let answers = batch.holder_of_all(cases);
    assert_eq!(answers, cases.iter().map(|c| fresh.holder_of(c)).collect::<Vec<_>>(), "{cases:?}");
    answers
}

#[test]
fn every_runner_preserves_individual_answers_in_order() {
    for (kind, prefix) in [("cargo", "r:sample/unit/sample::"), ("pytest", "r:sample/test_a.py::")] {
        fixture(kind, &[], |ctx| {
            let cases = ROWS.map(|(name, _)| TestCase::parse(&format!("{prefix}{name}"), &ctx.config.runners[0]).unwrap());
            match kind {
                "cargo" => compare(&Cargo::new(ctx, ctx.tracked), &Cargo::new(ctx, ctx.tracked), &cases.each_ref()),
                _ => compare(&Pytest(ctx), &Pytest(ctx), &cases.each_ref()),
            };
        });
    }
    package(|ctx, cases| {
        let fake = || runner_fake::Fake {
            holders: [(cases[0].id.clone(), B.into()), (cases[2].id.clone(), A.into())].into(),
            ..Default::default()
        };
        assert_eq!(compare(&fake(), &fake(), &cases), [Some(B.into()), None, Some(A.into())]);
        let ting = Counting::default();
        let swift = || Swift::new(ctx, ctx.tracked, Some(&ting), 1);
        compare(&swift(), &swift(), &cases);
    });
}

#[test]
fn swift_asks_once_per_target() {
    package(|ctx, cases| {
        let counts = ["batch", "persisted siblings"].map(|row| {
            let ting = Counting::default();
            let answers = if row == "batch" {
                Swift::new(ctx, ctx.tracked, Some(&ting), 1).holder_of_all(&cases)
            } else {
                let dir = ctx.state.join("swift/holders");
                fs::create_dir_all(&dir).unwrap();
                let hints = cases.map(|c| format!(r#""{}":["stale.swift"]"#, c.id)).join(",");
                fs::write(dir.join("sample.json"), format!(r#"{{"manifest":"stale","holders":{{{hints}}}}}"#)).unwrap();
                let swift = Swift::new(ctx, ctx.tracked, Some(&ting), 1);
                cases.iter().map(|c| swift.holder_of(c)).collect()
            };
            assert_eq!(answers, [Some(B.into()), Some(A.into()), Some(A.into())], "{row}");
            (row, ting.0.load(Relaxed))
        });
        assert_eq!(counts, [("batch", 1), ("persisted siblings", 1)]);
    });
}
