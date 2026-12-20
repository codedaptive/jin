// codechi:test zit
use super::review_k12::{declaring, isolated, write};
use super::*;

#[test]
fn mounted_test_placement() {
    if !isolated("cargo::zit_mounted::mounted_test_placement") {
        return;
    }
    let mut results = Vec::new();
    for (mount, attribute) in [("plain", ""), ("path", "#[path = \"service/service_start_tests.rs\"]\n")] {
        for scenario in ["correct listing", "stale kept placement", "index behind", "Ting fault with two harnesses",
            "shared name unknown first", "shared name placed first"] {
            if mount == "path" && scenario.starts_with("shared name") {
                continue;
            }
            let tracked = [".cargo/config.toml", "sample/Cargo.toml", "sample/Cargo.lock", "sample/input",
                "sample/src/lib.rs", "sample/src/service.rs", "sample/src/service/service_start_tests.rs", "sample/tests/other.rs",
                "sample/src/a.rs", "sample/src/b.rs"];
            fixture("cargo", &tracked, |ctx| {
                let top = ctx.evaluator.top();
                prepare(top);
                let config = &ctx.config.runners[0];
                let store = store_memory::Memory::default();
                let unknown = ting_fake::Fake::default();
                if scenario.starts_with("shared name") {
                    write(top, "sample/src/lib.rs", "mod a; mod b;\n");
                    write(top, "sample/src/a.rs", "#[test] fn it_works() {}\n");
                    write(top, "sample/src/b.rs", "#[test] fn it_works() {}\n");
                    let ting = declaring(&[("it_works", "sample/src/a.rs")]);
                    let first = if scenario == "shared name placed first" { &ting } else { &unknown };
                    let old = Cargo::new(ctx).with_build_reads(&store).with_ting(first);
                    old.list(config, "sample").unwrap_or_else(|e| panic!("{scenario}: {e:?}"));
                    let cargo = Cargo::new(ctx).with_build_reads(&store).with_ting(&ting);
                    let found = cargo.list(config, "sample").unwrap_or_else(|e| panic!("{scenario}: {e:?}"));
                    for (id, expected) in [("r:sample/unit/sample::a::it_works", "sample/src/a.rs"),
                        ("r:sample/unit/sample::b::it_works", "sample/src/")] {
                        assert!(found.tests.iter().any(|test| test == id), "{scenario}: {:?}", found.tests);
                        let actual = cargo.file_of(&TestCase::parse(id, config).unwrap());
                        results.push((format!("{scenario} {id}: actual {actual:?}, expected {expected}"),
                            actual.as_deref() == Ok(expected)));
                    }
                    return;
                }
                write(top, "sample/src/lib.rs", "pub mod service;\n");
                write(top, "sample/src/service.rs", &format!("pub fn answer() -> i32 {{ 42 }}\n#[cfg(test)]\n{attribute}mod service_start_tests;\n"));
                let file = "sample/src/service/service_start_tests.rs";
                let fault = scenario == "Ting fault with two harnesses";
                let body = if fault {
                    "mod integration { #[test] fn one_service_at_a_time_uses_a_state_dir() { assert_eq!(crate::service::answer(), 42); } #[test] fn another_case() {} }\n"
                } else {
                    "mod integration { #[test] fn one_service_at_a_time_uses_a_state_dir() { assert_eq!(crate::service::answer(), 42); } }\n"
                };
                let marked = format!("// codechi:test zit\n{body}");
                write(top, file, if scenario == "stale kept placement" { body } else { &marked });
                if fault {
                    write(top, "sample/tests/other.rs", "#[test] fn other_case() {}\n");
                }
                let case = TestCase::parse("r:sample/unit/sample::service::service_start_tests::integration::one_service_at_a_time_uses_a_state_dir", config).unwrap();
                let another = TestCase::parse("r:sample/unit/sample::service::service_start_tests::integration::another_case", config).unwrap();
                let other = TestCase::parse("r:sample/test/other::other_case", config).unwrap();
                let ting = declaring(&[("one_service_at_a_time_uses_a_state_dir", file), ("another_case", file),
                    ("other_case", "sample/tests/other.rs")]);
                let stale = declaring(&[("one_service_at_a_time_uses_a_state_dir", "sample/src/service.rs")]);
                let unready = ting_fake::Unready { reason: cjin_ting::NotReady::Missing };
                let first: &(dyn cjin_ting::Ting + Sync) = match scenario {
                    "correct listing" => &ting,
                    "stale kept placement" => &stale,
                    "Ting fault with two harnesses" => &unready,
                    _ => &unknown,
                };
                let old = Cargo::new(ctx).with_build_reads(&store).with_ting(first);
                let found = old.list(config, "sample").unwrap_or_else(|e| panic!("{mount}/{scenario}: {e:?}"));
                assert!(found.tests.iter().any(|test| test == &case.id), "{mount}/{scenario}: {:?}", found.tests);
                if fault {
                    for id in [&another.id, &other.id] {
                        assert!(found.tests.iter().any(|test| test == id), "{mount}/{scenario}: {:?}", found.tests);
                    }
                    results.push((format!("{mount}/{scenario} Ting fault was not reported"), old.ting_not_ready().is_some()));
                }
                if scenario == "correct listing" || scenario == "index behind" || fault {
                    let expected = if scenario == "correct listing" { file } else { "sample/src/" };
                    let actual = old.file_of(&case);
                    results.push((format!("{mount}/{scenario} first listing: actual {actual:?}, expected {expected}"),
                        actual.as_deref() == Ok(expected)));
                }
                if scenario == "correct listing" {
                    results.push((format!("{mount}/{scenario} nested file is not a test module"), old.is_test_module(file)));
                    let kept = Cargo::new(ctx).with_build_reads(&store).with_ting(&ting);
                    let actual = kept.file_of(&case);
                    results.push((format!("{mount}/{scenario} stored listing: actual {actual:?}, expected {file}"),
                        actual.as_deref() == Ok(file)));
                    return;
                }
                if scenario == "stale kept placement" {
                    let kept = Cargo::new(ctx).with_build_reads(&store).with_ting(&stale);
                    assert_eq!(kept.stored_file_of(&case).unwrap().as_deref(), Some("sample/src/service.rs"),
                        "{mount}/{scenario}: initially stored placement");
                    write(top, file, &marked);
                    ctx.evaluator.forget();
                }
                let cargo = Cargo::new(ctx).with_build_reads(&store).with_ting(&ting);
                if fault {
                    for test in [&case, &another, &other] {
                        let actual = cargo.stored_file_of(test);
                        results.push((format!("{mount}/{scenario} stored {}: actual {actual:?}, expected None", test.id),
                            matches!(actual, Ok(None))));
                    }
                    let actual = cargo.file_of(&case);
                    results.push((format!("{mount}/{scenario} before listing: actual {actual:?}, expected sample/src/"),
                        actual.as_deref() == Ok("sample/src/")));
                }
                let found = cargo.list(config, "sample").unwrap_or_else(|e| panic!("{mount}/{scenario}: {e:?}"));
                assert!(found.tests.iter().any(|test| test == &case.id), "{mount}/{scenario}: {:?}", found.tests);
                let actual = cargo.file_of(&case);
                results.push((format!("{mount}/{scenario} after listing: actual {actual:?}, expected {file}"), actual.as_deref() == Ok(file)));
                if fault {
                    for (test, expected) in [(&another, file), (&other, "sample/tests/other.rs")] {
                        let actual = cargo.file_of(test);
                        results.push((format!("{mount}/{scenario} after listing {}: actual {actual:?}, expected {expected}", test.id),
                            actual.as_deref() == Ok(expected)));
                    }
                }
            });
        }
    }
    let failures: Vec<_> = results.iter().filter(|(_, passed)| !passed).map(|(message, _)| message.as_str()).collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
