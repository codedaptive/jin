use std::path::Path;

use checks::{Check, Cover, Kind};
use receipts::{CoverEntry, EntryContent};

use super::command_input::CommandInput::{Covered, Outside};
use super::command_input_words;

#[test]
fn command_words_name_inputs_from_the_run_folder() {
    let probe = |path: &Path| match path.to_str()? {
        "/repo" | "/repo/sub" | "/repo/build" | "/other" | "/repo/.jin" => Some(true),
        "/repo/x.py" | "/repo/sub/y" | "/repo/ignored" | "/outside" | "/repo/jin.toml" | "/repo/sub/jin.toml"
        | "/repo/validation/jin/x" | "/repo/results" => Some(false),
        _ => None,
    };
    let entries = ["x.py", "sub/y", "jin.toml", "sub/jin.toml", "validation/jin/x", ".jin/cache", "results"]
        .map(|path| CoverEntry {
            path: path.into(),
            content: EntryContent::File { executable: false, bytes: vec![], id: None },
        });
    let top = "jin.toml";
    for (file, words, expected) in [
        (top, vec!["sh", "x.py"], vec![Covered("x.py".into())]),
        (top, vec!["pytest", "sub"], vec![Covered("sub".into())]),
        (top, vec!["pytest", "."], vec![Covered(".".into())]),
        (top, vec!["sh", "ignored"], vec![Outside { entry: "ignored".into(), full: "/repo/ignored".into() }]),
        (top, vec!["sh", "build"], vec![]),
        (top, vec!["sh", "/outside"], vec![Outside { entry: "/outside".into(), full: "/outside".into() }]),
        (top, vec!["sh", "/other"], vec![]),
        (top, vec!["sh", "missing"], vec![]),
        (top, vec!["sh", "--x=x.py"], vec![]),
        (top, vec!["sh", "-c", "x.py"], vec![]),
        (top, vec!["/bin/bash", "-ec", "x.py"], vec![]),
        (top, vec!["sh", "--c", "x.py"], vec![Covered("x.py".into())]),
        (top, vec!["python3", "-c", "x.py"], vec![Covered("x.py".into())]),
        (top, vec!["sh", "jin.toml", "sub/jin.toml", "validation/jin/x", ".jin"], vec![]),
        (top, vec!["sh", "results"], vec![]),
        ("sub/jin.toml", vec!["sh", "./y", "../x.py"], vec![Covered("sub/y".into()), Covered("x.py".into())]),
        (top, vec!["sh", "/repo/x.py"], vec![Covered("x.py".into())]),
        (
            top,
            vec!["sh", "x.py", "./x.py", "../outside", "/outside"],
            vec![Covered("x.py".into()), Outside { entry: "../outside".into(), full: "/outside".into() }],
        ),
    ] {
        let run = words.iter().map(|word| word.to_string()).collect();
        let mut check = Check::new("test".into(), file.into(), run, Kind::Command, Cover::Repository);
        check.results = Some("results".into());
        assert_eq!(command_input_words(&check, Path::new("/repo"), &entries, &probe), expected, "{words:?}");
    }
}
