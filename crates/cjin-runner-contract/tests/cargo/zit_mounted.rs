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
        for scenario in ["no kept placement", "stale kept placement", "index behind", "Ting fault with two harnesses",
            "shared name", "shared name partly kept"] {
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
                    let first = if scenario == "shared name partly kept" { &ting } else { &unknown };
                    let old = Cargo::new(ctx).with_build_reads(&store).with_ting(first);
                    let found = old.list(config, "sample").unwrap_or_else(|e| panic!("{scenario}: {e:?}"));
                    let a = "r:sample/unit/sample::a::it_works";
                    let b = "r:sample/unit/sample::b::it_works";
                    if scenario == "shared name partly kept" {
                        let kept = Cargo::new(ctx).with_build_reads(&store).with_ting(&ting);
                        assert_eq!(kept.stored_file_of(&TestCase::parse(a, config).unwrap()).unwrap().as_deref(),
                            Some("sample/src/a.rs"), "{scenario}: stored a");
                        assert_eq!(kept.stored_file_of(&TestCase::parse(b, config).unwrap()).unwrap(), None,
                            "{scenario}: stored b");
                    }
                    let cargo = Cargo::new(ctx).with_build_reads(&store).with_ting(&ting);
                    for (id, expected) in [(b, "sample/src/"), (a, "sample/src/a.rs")] {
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
                let id = "r:sample/unit/sample::service::service_start_tests::integration::one_service_at_a_time_uses_a_state_dir";
                let case = TestCase::parse(id, config).unwrap();
                if scenario != "no kept placement" {
                    let stale = declaring(&[("one_service_at_a_time_uses_a_state_dir", "sample/src/service.rs")]);
                    let unready = ting_fake::Unready { reason: cjin_ting::NotReady::Missing };
                    let first: &(dyn cjin_ting::Ting + Sync) = if fault { &unready }
                        else if scenario == "stale kept placement" { &stale } else { &unknown };
                    let old = Cargo::new(ctx).with_build_reads(&store).with_ting(first);
                    let found = old.list(config, "sample").unwrap_or_else(|e| panic!("{mount}/{scenario}: {e:?}"));
                    assert!(found.tests.iter().any(|test| test == id), "{mount}/{scenario}: {:?}", found.tests);
                    if fault {
                        let another = TestCase::parse("r:sample/unit/sample::service::service_start_tests::integration::another_case", config).unwrap();
                        let other = TestCase::parse("r:sample/test/other::other_case", config).unwrap();
                        assert!(found.tests.iter().any(|test| test == &another.id), "{mount}/{scenario}: {:?}", found.tests);
                        assert!(found.tests.iter().any(|test| test == &other.id), "{mount}/{scenario}: {:?}", found.tests);
                        let failing = Cargo::new(ctx).with_build_reads(&store).with_ting(&unready);
                        let actual = failing.file_of(&case);
                        results.push((format!("{mount}/{scenario} failing Ting: actual {actual:?}, expected Err"), actual.is_err()));
                        let actual = failing.file_of(&another);
                        results.push((format!("{mount}/{scenario} later failing Ting: actual {actual:?}, expected Err"), actual.is_err()));
                        let actual = failing.file_of(&other);
                        results.push((format!("{mount}/{scenario} other with failing Ting: actual {actual:?}, expected sample/tests/other.rs"),
                            actual.as_deref() == Ok("sample/tests/other.rs")));
                    }
                    if scenario == "stale kept placement" {
                        let kept = Cargo::new(ctx).with_build_reads(&store).with_ting(&stale);
                        let stored = kept.stored_file_of(&case);
                        results.push((format!("{mount}/{scenario} initially stored: {stored:?}, expected sample/src/service.rs"),
                            stored.as_ref().ok().and_then(|value| value.as_deref()) == Some("sample/src/service.rs")));
                        write(top, file, &marked);
                        ctx.evaluator.forget();
                    }
                }
                let mut declarations = vec![("one_service_at_a_time_uses_a_state_dir", file), ("other_case", "sample/tests/other.rs")];
                if fault {
                    declarations.push(("another_case", file));
                }
                let ting = declaring(&declarations);
                let cargo = Cargo::new(ctx).with_build_reads(&store).with_ting(&ting);
                if scenario != "no kept placement" {
                    let actual = cargo.file_of(&case);
                    results.push((format!("{mount}/{scenario} before listing: actual {actual:?}, expected {file}"), actual.as_deref() == Ok(file)));
                    if fault {
                        let another = TestCase::parse("r:sample/unit/sample::service::service_start_tests::integration::another_case", config).unwrap();
                        let actual = cargo.file_of(&another);
                        results.push((format!("{mount}/{scenario} another before listing: actual {actual:?}, expected {file}"),
                            actual.as_deref() == Ok(file)));
                        let other = TestCase::parse("r:sample/test/other::other_case", config).unwrap();
                        let actual = cargo.file_of(&other);
                        results.push((format!("{mount}/{scenario} other before listing: actual {actual:?}, expected sample/tests/other.rs"),
                            actual.as_deref() == Ok("sample/tests/other.rs")));
                    }
                }
                let found = cargo.list(config, "sample").unwrap_or_else(|e| panic!("{mount}/{scenario}: {e:?}"));
                assert!(found.tests.iter().any(|test| test == id), "{mount}/{scenario}: {:?}", found.tests);
                let module = cargo.is_test_module(file);
                let actual = cargo.file_of(&case);
                results.push((format!("{mount}/{scenario} after listing: actual {actual:?}, expected {file}, test module {module}"),
                    actual.as_deref() == Ok(file) && module));
            });
        }
    }
    let failures: Vec<_> = results.iter().filter(|(_, passed)| !passed).map(|(message, _)| message.as_str()).collect();
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
