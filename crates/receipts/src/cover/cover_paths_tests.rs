use checks::{read_checks, Check, CheckFile};

use super::cover_paths;

fn check(fields: &str) -> Check {
    let text = format!("[[check]]\nid = \"a\"\n{fields}");
    let read = read_checks(&[CheckFile { path: "tensile.toml".into(), text }], &|_| true);
    assert_eq!(read.problems, Vec::new());
    read.checks.into_iter().next().unwrap()
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

/// One case: its name, the bases, the check, the pinning paths and the listing expected.
type Row<'a> = (&'a str, &'a [&'a str], &'a Check, &'a [&'a str], Option<&'a [&'a str]>);

#[test]
fn cover_paths_lists_bases_also_starts_and_pinning() {
    let plain = check("run = \"cargo test\"\n");
    let script = check("run = \"tools/check.sh\"\nkind = \"command\"\nalso = [\"fixtures/\", \"src/\"]\n");
    let rows: [Row; 3] = [
        ("bases holding . are the whole repository", &["src", "."], &plain, &[], None),
        ("dot with also, starts and pinning is still everything", &["."], &script, &["Cargo.lock"], None),
        (
            "bases, also, starts and pinning together, sorted and unique",
            &["src", "lib"],
            &script,
            &["Cargo.lock", "lib"],
            Some(&["Cargo.lock", "fixtures", "lib", "src", "tools/check.sh"]),
        ),
    ];
    for (name, bases, check, pinning, expected) in rows {
        let got = cover_paths(&strings(bases), check, &strings(pinning));
        assert_eq!(got, expected.map(strings), "{name}");
    }
}
