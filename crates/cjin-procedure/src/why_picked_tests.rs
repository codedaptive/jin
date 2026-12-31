// codechi:test zut
use crate::selection::Selection;
use crate::why_picked::why_picked;

const TEST: &str = "rs:a/unit/a::t";

#[test]
fn why_picked_names_each_sure_reason_and_no_uncertain_file_of_its_own() {
    let inside = |file: &str| file.starts_with("a/");
    for (label, map, key, changed, owned, file, target, expected) in [
        ("a full run that owns it", "all", "", "", true, "a/x.rs", false, vec!["why"]),
        ("a full run that does not own it", "all", "", "", false, "a/x.rs", false, vec![]),
        ("its own file", "files", "a/x.rs", "", false, "a/x.rs", false, vec!["why"]),
        ("another file", "files", "a/y.rs", "", false, "a/x.rs", false, vec![]),
        ("its id", "ids", TEST, "", false, "a/x.rs", false, vec!["why"]),
        ("another id", "ids", "rs:a/unit/a::u", "", false, "a/x.rs", false, vec![]),
        ("only its own file, uncertain", "uncertain", "a/x.rs", "", true, "a/x.rs", false, vec![]),
        ("a picked file its target holds", "files", "a/y.rs", "", false, "a/src", true, vec!["reached"]),
        ("a changed file its target holds", "", "", "a/y.rs", false, "a/src", true, vec!["reached"]),
        ("a changed file outside its target", "", "", "b/y.rs", false, "a/src", true, vec![]),
        ("a changed file with no target", "", "", "a/y.rs", false, "a/x.rs", false, vec![]),
        ("its id and its target", "ids", TEST, "a/y.rs", false, "a/src", true, vec!["why", "reached"]),
    ] {
        let mut picked = Selection::default();
        match map {
            "all" => picked.all = Some("why".into()),
            "files" => Selection::add(&mut picked.files, key, "why".into()),
            "ids" => Selection::add(&mut picked.ids, key, "why".into()),
            "uncertain" => Selection::add(&mut picked.uncertain, key, "why".into()),
            _ => {}
        }
        let holds: &dyn Fn(&str) -> bool = &inside;
        let why = why_picked(&picked, &[changed.to_string()], owned, TEST, file, target.then(|| ("reached".to_string(), holds)));
        assert_eq!(why, expected, "{label}");
    }
}
