// codechi:test zit
use super::review_k12::{declaring, isolated, write};
use super::*;

#[test]
fn mounted_test_placement() {
    if !isolated("cargo::zit_mounted::mounted_test_placement") {
        return;
    }
    let mut results = Vec::new();
    for (mount, attribute) in [("plain", ""), ("path", "#[path = \"service_start_tests.rs\"]\n")] {
        for (scenario, initial) in [("no kept placement", None), ("changed file", Some(false)),
            ("index behind", Some(true)), ("Ting fault with two harnesses", Some(true))] {
            let tracked = [".cargo/config.toml", "sample/Cargo.toml", "sample/Cargo.lock", "sample/input",
                "sample/src/lib.rs", "sample/src/service.rs", "sample/src/service/service_start_tests.rs", "sample/tests/other.rs"];
            fixture("cargo", &tracked, |ctx| {
                let top = ctx.evaluator.top();
                prepare(top);
                write(top, "sample/src/lib.rs", "pub mod service;\n");
                write(top, "sample/src/service.rs", &format!("pub fn answer() -> i32 {{ 42 }}\n#[cfg(test)]\n{attribute}mod service_start_tests;\n"));
                let file = "sample/src/service/service_start_tests.rs";
                let body = "mod integration { #[test] fn one_service_at_a_time_uses_a_state_dir() { assert_eq!(crate::service::answer(), 42); } }\n";
                let marked = format!("// codechi:test zit\n{body}");
                write(top, file, if initial == Some(false) { body } else { &marked });
                let fault = scenario == "Ting fault with two harnesses";
                if fault {
                    write(top, "sample/tests/other.rs", "#[test] fn other_case() {}\n");
                }
                let config = &ctx.config.runners[0];
                let store = store_memory::Memory::default();
                let id = "r:sample/unit/sample::service::service_start_tests::integration::one_service_at_a_time_uses_a_state_dir";
                let case = TestCase::parse(id, config).unwrap();
                if let Some(was_marked) = initial {
                    let unknown = ting_fake::Fake::default();
                    let unready = ting_fake::Unready { reason: cjin_ting::NotReady::Missing };
                    let first: &(dyn cjin_ting::Ting + Sync) = if fault { &unready } else { &unknown };
                    let old = Cargo::new(ctx).with_build_reads(&store).with_ting(first);
                    let found = old.list(config, "sample").unwrap_or_else(|e| panic!("{mount}/{scenario}: {e:?}"));
                    assert!(found.tests.iter().any(|test| test == id), "{mount}/{scenario}: {:?}", found.tests);
                    if fault {
                        assert!(found.tests.iter().any(|test| test == "r:sample/test/other::other_case"), "{mount}/{scenario}: {:?}", found.tests);
                    } else {
                        let initial_file = old.file_of(&case).unwrap();
                        let kept = Cargo::new(ctx).with_build_reads(&store).with_ting(&unknown);
                        let stored = kept.stored_file_of(&case).unwrap();
                        results.push((format!("{mount}/{scenario} initial: actual {initial_file}, stored {stored:?}"),
                            initial_file == "sample/src/" && stored.is_none()));
                    }
                    if !was_marked {
                        write(top, file, &marked);
                        ctx.evaluator.forget();
                    }
                }
                let ting = declaring(&[("one_service_at_a_time_uses_a_state_dir", file), ("other_case", "sample/tests/other.rs")]);
                let cargo = Cargo::new(ctx).with_build_reads(&store).with_ting(&ting);
                if initial.is_some() {
                    let actual = cargo.file_of(&case).unwrap();
                    results.push((format!("{mount}/{scenario} before listing: actual {actual}, expected {file}"), actual == file));
                    if fault {
                        let other = TestCase::parse("r:sample/test/other::other_case", config).unwrap();
                        let actual = cargo.file_of(&other).unwrap();
                        results.push((format!("{mount}/{scenario} other before listing: actual {actual}, expected sample/tests/other.rs"),
                            actual == "sample/tests/other.rs"));
                    }
                }
                let found = cargo.list(config, "sample").unwrap_or_else(|e| panic!("{mount}/{scenario}: {e:?}"));
                assert!(found.tests.iter().any(|test| test == id), "{mount}/{scenario}: {:?}", found.tests);
                let module = cargo.is_test_module(file);
                let compiled = cargo.builds_from(&case, file);
                let actual = cargo.file_of(&case).unwrap();
                results.push((format!("{mount}/{scenario} after listing: actual {actual}, expected {file}, test module {module}, builds_from {compiled:?}"),
                    actual == file && module));
            });
        }
    }
    assert!(results.iter().all(|(_, passed)| *passed), "{}", results.iter().map(|(message, passed)|
        format!("{} {message}", if *passed { "PASS" } else { "FAIL" })).collect::<Vec<_>>().join("\n"));
}
