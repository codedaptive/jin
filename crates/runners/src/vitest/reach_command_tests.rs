// The commands are vitest's CLI: the files are positional file filters, appended after the run's own words.

use std::path::Path;

use super::reach_command::reach_command;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

/// One case: its name, the check's `run`, the test files and the narrowed command expected.
type Row<'a> = (&'a str, &'a str, &'a str, Option<&'a str>);

#[test]
fn appends_the_files_as_filters() {
    let rows: [Row; 9] = [
        ("vitest itself", "vitest run", "src/a.test.ts", Some("vitest run src/a.test.ts")),
        ("through npx", "npx vitest run", "src/a.test.ts", Some("npx vitest run src/a.test.ts")),
        (
            "files in the order given",
            "pnpm exec vitest run",
            "web/z.spec.ts src/a.test.ts",
            Some("pnpm exec vitest run web/z.spec.ts src/a.test.ts"),
        ),
        ("the run's own filter kept", "vitest run src/core", "src/a.test.ts", Some("vitest run src/core src/a.test.ts")),
        ("no files", "vitest run", "", None),
        ("make target", "make test", "src/a.test.ts", None),
        ("npm script", "npm test", "src/a.test.ts", None),
        ("a -- word", "vitest run -- --silent", "src/a.test.ts", None),
        ("a -- word before vitest", "npm exec -- vitest run", "src/a.test.ts", None),
    ];
    for (case, run, files, expected) in rows {
        assert_eq!(reach_command(&words(run), &words(files), Path::new("/repo"), true), expected.map(words), "{case}");
    }
}
