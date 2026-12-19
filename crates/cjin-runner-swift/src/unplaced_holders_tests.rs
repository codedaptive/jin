// codechi:test zut
use super::unplaced_holders;
use crate::{Kept, Target};

#[test]
fn unplaced_holders_answers_from_saved_holders_or_every_file_the_target_is_built_from() {
    let target = Target {
        name: "A".into(), module: "A".into(), test: true, folder: "Tests/A".into(),
        files: ["Tests/A/Test.swift", "Tests/A/Extra.swift", "Tests/A/Helper.c", "Tests/A/Fixtures"].map(String::from).into(),
        resources: vec!["Tests/A/Fixtures".into()], ..Target::default()
    };
    let built_from: Vec<String> = ["Tests/A/Test.swift", "Tests/A/Extra.swift", "Tests/A/Helper.c", "Tests/A/Fixtures"].map(String::from).into();
    let present = |f: &str| f != "Tests/A/Gone.swift" && f != "Tests/A/Fixtures/gone.json";
    let rows: [(Option<Vec<&str>>, Vec<String>); 7] = [
        (Some(vec!["Tests/A/Fixtures/gone.json"]), built_from.clone()),
        (Some(vec!["Tests/A/Fixtures/gone.json", "Tests/A/Extra.swift"]), vec!["Tests/A/Extra.swift".into()]),
        (None, built_from.clone()),
        (Some(vec![]), built_from.clone()),
        (Some(vec!["Tests/A/Extra.swift"]), vec!["Tests/A/Extra.swift".into()]),
        (Some(vec!["Tests/A/Helper.c", "Tests/A/Fixtures/data.json", "Other/X.swift"]),
            vec!["Tests/A/Helper.c".into(), "Tests/A/Fixtures/data.json".into()]),
        (Some(vec!["Tests/A/Gone.swift", "Other/X.swift"]), built_from.clone()),
    ];
    for (saved, expected) in rows {
        let saved = saved.map(|s| Kept { holders: s.into_iter().map(String::from).collect(), file: None });
        assert_eq!(unplaced_holders(saved.as_ref(), &target, present), Kept { holders: expected, file: None }, "{saved:?}");
    }
    for (files, saved, expected) in [
        (vec!["Tests/A/Test.swift"], None, Some("Tests/A/Test.swift")),
        (vec!["Tests/A/Test.swift", "Tests/A/Extra.swift"], None, None),
        (vec!["Tests/A/Test.swift"], Some("Tests/A/Gone.swift"), Some("Tests/A/Test.swift")),
    ] {
        let target = Target { files: files.into_iter().map(String::from).collect(), ..Target::default() };
        let saved = saved.map(|file| Kept { holders: vec![], file: Some(file.into()) });
        let found = unplaced_holders(saved.as_ref(), &target, present);
        assert_eq!(found.file.as_deref(), expected, "{:?} {saved:?}", target.files);
    }
    for (file, exists, expected) in [
        ("Tests/A/Test.swift", true, Some("Tests/A/Test.swift")),
        ("Tests/A/Test.swift", false, None),
        ("Tests/A/Fixtures/data.json", true, None),
    ] {
        let saved = Kept { holders: vec!["Tests/A/Extra.swift".into()], file: Some(file.into()) };
        let found = unplaced_holders(Some(&saved), &target, |path| path != file || exists);
        assert_eq!(found.file.as_deref(), expected, "{file} present={exists}");
    }
}
