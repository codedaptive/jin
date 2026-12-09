use super::seam_answer;
use crate::report::{Problem, LISTING_FIX};
use crate::seam::SeamError;

fn unreadable(file: &str) -> Problem {
    Problem { file: file.into(), line: 1, col: 1, what: "cannot be read: denied".into(), fix: "fix it".into() }
}

/// A check file not on disk whose folder's absent paths cannot be listed, as `seam::unknown_check_files` makes it.
fn unlisted(file: &str) -> Problem {
    Problem { file: file.into(), line: 1, col: 1, what: "cannot be told: jj failed".into(), fix: LISTING_FIX.into() }
}

#[test]
fn unreadable_receipts_are_could_not_finish_with_the_next_step_by_verb() {
    let rows: &[(&str, Vec<Problem>, &'static str, bool, &str)] = &[
        (
            "checks, one file",
            vec![unreadable("validation/jin/a/x.json")],
            "checks",
            false,
            "next: validation/jin/a/x.json cannot be read: make it readable, then run ccjin checks again\n",
        ),
        (
            "checks, two files",
            vec![unreadable("validation/jin/a/x.json"), unreadable("validation/jin/a/y.json")],
            "checks",
            false,
            "next: validation/jin/a/x.json, validation/jin/a/y.json cannot be read: make them readable, then run \
             ccjin checks again\n",
        ),
        (
            "status, one check file the listing could not tell",
            vec![unlisted("out/jin.toml")],
            "status",
            false,
            "next: out/jin.toml cannot be told left out from deleted: make the listing work (in a jj folder, where jj \
             runs), then run ccjin status again\n",
        ),
        (
            "checks, an unreadable receipt and a check file the listing could not tell",
            vec![unlisted("out/jin.toml"), unreadable("validation/jin/a/x.json")],
            "checks",
            false,
            "next: validation/jin/a/x.json cannot be read: make it readable; out/jin.toml cannot be told left out \
             from deleted: make the listing work (in a jj folder, where jj runs), then run ccjin checks again\n",
        ),
        (
            "proven, one file",
            vec![unreadable("validation/jin/a/x.json")],
            "proven",
            false,
            "validation/jin/a/x.json:1:1  cannot be read: denied  fix it\n\
             next: validation/jin/a/x.json cannot be read from the commit: find the damaged objects with git fsck \
             and restore them (for example from the remote), then run ccjin proven again\n",
        ),
        (
            "proven, one file, json",
            vec![unreadable("validation/jin/a/x.json")],
            "proven",
            true,
            "{\"verb\":\"proven\",\"commit\":null,\"checks\":[],\"problems\":[{\"file\":\"validation/jin/a/x.json\",\
             \"line\":1,\"col\":1,\"what\":\"cannot be read: denied\",\"fix\":\"fix it\"}],\"partial\":false,\
             \"exit\":5,\"next\":\"validation/jin/a/x.json cannot be read from the commit: find the damaged \
             objects with git fsck and restore them (for example from the remote), then run ccjin proven again\"}\n",
        ),
    ];
    let mut failures = Vec::new();
    for (name, problems, verb, json, want) in rows {
        let a = seam_answer(&SeamError::Unreadable(problems.clone()), verb, *json);
        if a.code != 5 || !a.stdout.ends_with(want) {
            failures.push(format!("{name}: exit {}, stdout {:?}", a.code, a.stdout));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
