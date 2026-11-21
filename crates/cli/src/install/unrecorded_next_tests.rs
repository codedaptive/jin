use std::path::PathBuf;

use super::unrecorded_next::unrecorded_next;
use super::RecordEntry;

fn file(path: &str) -> RecordEntry {
    RecordEntry::File(PathBuf::from(path))
}

fn dir(path: &str) -> RecordEntry {
    RecordEntry::Dir(PathBuf::from(path))
}

const NONE_BEFORE: &str = "the install record was not written, so tensile uninstall will not remove what this run \
                           placed. ";
const KEPT: &str = "the install record was not written; the earlier record is kept, so tensile uninstall covers what \
                    it names but not what this run added. ";
const AGAIN: &str = "; or fix the cause and run tensile install again";

#[test]
fn each_case_names_only_what_this_run_added() {
    let tn = RecordEntry::Link(PathBuf::from("/h/.local/bin/tn"), PathBuf::from("/h/.local/bin/tensile"));
    let rows = [
        (
            vec![],
            vec![],
            "the install record was not written, and this run placed nothing; fix the cause and run tensile install \
             again"
                .to_string(),
        ),
        (
            vec![],
            vec![dir("/h/.local/state/tensile"), file("/h/.local/bin/tensile")],
            format!(
                "{NONE_BEFORE}Remove these by hand: /h/.local/bin/tensile; then remove each of these folders only if \
                 it is empty: /h/.local/state/tensile{AGAIN}"
            ),
        ),
        (
            vec![],
            vec![dir("/h/a"), dir("/h/a/b")],
            format!("{NONE_BEFORE}Remove each of these folders by hand only if it is empty: /h/a/b, /h/a{AGAIN}"),
        ),
        (
            vec![dir("/h")],
            vec![dir("/h"), dir("/h/a"), dir("/h/a/b"), dir("/h/a")],
            format!("{KEPT}Remove each of these folders by hand only if it is empty: /h/a/b, /h/a{AGAIN}"),
        ),
        (
            vec![file("/h/t")],
            vec![file("/h/t"), file("/h/t")],
            "the install record was not written; the earlier record is kept and names everything this run placed, so \
             tensile uninstall still covers it; fix the cause and run tensile install again"
                .to_string(),
        ),
        (
            vec![file("/h/t")],
            vec![file("/h/t"), file("/h/b"), file("/h/t"), file("/h/b")],
            format!("{KEPT}Remove these by hand: /h/b{AGAIN}"),
        ),
        (
            vec![],
            vec![file("/h/z"), tn, file("/h/a")],
            format!("{NONE_BEFORE}Remove these by hand: /h/z, /h/.local/bin/tn, /h/a{AGAIN}"),
        ),
    ];
    for (earlier, placed, want) in rows {
        assert_eq!(unrecorded_next(&earlier, &placed), want, "{placed:?}");
    }
}
