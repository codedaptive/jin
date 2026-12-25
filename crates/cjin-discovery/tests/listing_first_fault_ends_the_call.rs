// codechi:test zit
use cjin_cases::{RunnerConfig, TestCase};
use cjin_discovery::discover_picked;
use cjin_runner::{Discovery, ListingError, RunError, Runner, TestRun};
use store_memory::Memory;

struct Fake(Vec<(&'static str, &'static str)>);

impl Runner for Fake {
    fn list(&self, _: &RunnerConfig, root: &str) -> Result<Discovery, ListingError> {
        let (_, text) = self.0.iter().find(|(path, _)| *path == root).unwrap();
        Err(ListingError::Fatal((*text).into()))
    }
    fn run_file(&self, _: &[&TestCase]) -> Result<Vec<TestRun>, RunError> { unreachable!() }
    fn stored_file_of(&self, _: &TestCase) -> Result<Option<String>, String> { Ok(None) }
}

#[test]
fn listing_first_fault_ends_the_call() {
    for (name, listings, fatal, faulted, messages, failed) in [
        (
            "tagged then untagged",
            vec![
                ("a", "4:a could not run\ntool fault: tool-missing; slower path: install it"),
                ("b", "b holds no Package.swift.\ntool fault: internal; slower path: the tests run by their own tool, without Jin"),
            ],
            None,
            vec![
                ("s:a", "a could not run\ntool fault: tool-missing; slower path: install it"),
                ("s:b", "b holds no Package.swift.\ntool fault: internal; slower path: the tests run by their own tool, without Jin"),
            ],
            vec![],
            vec!["s:a", "s:b"],
        ),
        (
            "untagged then tagged",
            vec![
                ("a", "a holds no Package.swift.\ntool fault: internal; slower path: the tests run by their own tool, without Jin"),
                ("b", "4:b could not run\ntool fault: tool-missing; slower path: install it"),
            ],
            Some("4:a holds no Package.swift.\ntool fault: internal; slower path: the tests run by their own tool, without Jin"),
            vec![("s:b", "b could not run\ntool fault: tool-missing; slower path: install it")],
            vec!["s:a: a holds no Package.swift.\ntool fault: internal; slower path: the tests run by their own tool, without Jin"],
            vec!["s:a", "s:b"],
        ),
        (
            "tagged then untagged then build",
            vec![
                ("a", "4:a could not run\ntool fault: tool-missing; slower path: install it"),
                ("b", "b holds no Package.swift.\ntool fault: internal; slower path: the tests run by their own tool, without Jin"),
                ("c", "1:c does not compile"),
            ],
            Some("1:c does not compile"),
            vec![
                ("s:a", "a could not run\ntool fault: tool-missing; slower path: install it"),
                ("s:b", "b holds no Package.swift.\ntool fault: internal; slower path: the tests run by their own tool, without Jin"),
            ],
            vec!["s:c: 1:c does not compile"],
            vec!["s:a", "s:b", "s:c"],
        ),
        (
            "untagged then tagged then build",
            vec![
                ("a", "a holds no Package.swift.\ntool fault: internal; slower path: the tests run by their own tool, without Jin"),
                ("b", "4:b could not run\ntool fault: tool-missing; slower path: install it"),
                ("c", "1:c does not compile"),
            ],
            Some("1:c does not compile"),
            vec![
                ("s:a", "a holds no Package.swift.\ntool fault: internal; slower path: the tests run by their own tool, without Jin"),
                ("s:b", "b could not run\ntool fault: tool-missing; slower path: install it"),
            ],
            vec!["s:c: 1:c does not compile"],
            vec!["s:a", "s:b", "s:c"],
        ),
    ] {
        let config = RunnerConfig {
            name: "s".into(),
            kind: "swift".into(),
            roots: listings.iter().map(|(root, _)| (*root).into()).collect(),
            program: None,
        };
        let runner = Fake(listings);
        let (_, _, _, refused) = discover_picked(
            &[config], &|_| &runner, &|_| {}, &|_| "1".into(), &Memory::default(), &|_| false,
        ).unwrap();
        assert_eq!(refused.fatal.as_deref(), fatal, "{name}: fatal");
        assert_eq!(
            refused.faulted.iter().map(|(source, text)| (source.as_str(), text.as_str())).collect::<Vec<_>>(),
            faulted,
            "{name}: faulted",
        );
        assert_eq!(refused.messages, messages, "{name}: messages");
        assert_eq!(refused.failed, failed, "{name}: failed");
    }
}
