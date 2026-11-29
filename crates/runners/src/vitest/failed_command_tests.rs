// Names are as read_tests gives them (`<file> > <suite> > <test>`); the commands are vitest's CLI: positional file
// filters and `-t <pattern>`, a JavaScript regular expression matched against the suite and test names joined by
// " > " (vitest 5.1.1's fullTestName) or, in vitest 4.1.12, by spaces (getTaskFullName).

use super::failed_command;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

fn strings(items: &[&str]) -> Vec<String> {
    items.iter().map(|item| item.to_string()).collect()
}

/// One case: its name, the check's `run`, the named tests and the narrowed command expected.
type Row<'a> = (&'a str, &'a str, &'a [&'a str], Option<&'a [&'a str]>);

#[test]
fn narrows_the_run_to_the_named_tests() {
    let rows: [Row; 22] = [
        ("no name", "npx vitest run", &[], None),
        ("no vitest name", "npx vitest run", &["adds"], None),
        ("-t already set", "npx vitest run -t sum", &["src/a.test.ts > a > b"], None),
        ("--testNamePattern already set", "vitest run --testNamePattern sum", &["src/a.test.ts > a > b"], None),
        ("-t= already set", "vitest run -t=sum", &["src/a.test.ts > a > b"], None),
        ("--testNamePattern= already set", "vitest run --testNamePattern=sum", &["src/a.test.ts > a > b"], None),
        // Make reads `-t` as touch: it would exit 0 and run no test, so these runs are run whole.
        ("make target", "make test", &["src/a.test.ts > sum > adds"], None),
        ("make target named vitest", "make vitest", &["src/a.test.ts > sum > adds"], None),
        ("npm script", "npm test", &["src/a.test.ts > sum > adds"], None),
        (
            "vitest itself",
            "vitest run",
            &["src/a.test.ts > sum > adds"],
            Some(&["vitest", "run", "src/a.test.ts", "-t", "(?:^| )(?:sum(?: | > )adds)$"]),
        ),
        (
            "one test",
            "npx vitest run",
            &["src/sum.test.ts > sum > subtracts"],
            Some(&["npx", "vitest", "run", "src/sum.test.ts", "-t", "(?:^| )(?:sum(?: | > )subtracts)$"]),
        ),
        (
            "two files in first-seen order, each once, it.each rows escaped",
            "pnpm exec vitest run --project engine",
            &[
                "src/sum.test.ts > sum > adds 1 + 2 = 3",
                "src/clock.test.ts > ticks",
                "src/sum.test.ts > sum > adds 2 + 2 = 5",
            ],
            Some(&[
                "pnpm",
                "exec",
                "vitest",
                "run",
                "--project",
                "engine",
                "src/sum.test.ts",
                "src/clock.test.ts",
                "-t",
                r"(?:^| )(?:sum(?: | > )adds 1 \+ 2 = 3|ticks|sum(?: | > )adds 2 \+ 2 = 5)$",
            ]),
        ),
        (
            "every special character",
            "vitest run",
            &[r"src/re.test.ts > re > a\b^c$d.e*f+g?h(i)j[k]l{m}n|o"],
            Some(&["vitest", "run", "src/re.test.ts", "-t", r"(?:^| )(?:re(?: | > )a\\b\^c\$d\.e\*f\+g\?h\(i\)j\[k\]l\{m\}n\|o)$"]),
        ),
        (
            "yarn vitest run", "yarn vitest run", &["src/a.test.ts > sum > adds"],
            Some(&["yarn", "vitest", "run", "src/a.test.ts", "-t", "(?:^| )(?:sum(?: | > )adds)$"]),
        ),
        (
            "yarn run vitest", "yarn run vitest", &["src/a.test.ts > sum > adds"],
            Some(&["yarn", "run", "vitest", "src/a.test.ts", "-t", "(?:^| )(?:sum(?: | > )adds)$"]),
        ),
        (
            "bunx", "bunx vitest run", &["src/a.test.ts > sum > adds"],
            Some(&["bunx", "vitest", "run", "src/a.test.ts", "-t", "(?:^| )(?:sum(?: | > )adds)$"]),
        ),
        (
            "bun x", "bun x vitest run", &["src/a.test.ts > sum > adds"],
            Some(&["bun", "x", "vitest", "run", "src/a.test.ts", "-t", "(?:^| )(?:sum(?: | > )adds)$"]),
        ),
        // vitest 5.1.1 printed this name for the launchers ZIT's sample and matches `-t` against "launcher > flaky".
        (
            "vitest 5.1.1 sample", "vitest run --globals", &["sample.test.js > launcher > flaky"],
            Some(&["vitest", "run", "--globals", "sample.test.js", "-t", "(?:^| )(?:launcher(?: | > )flaky)$"]),
        ),
        ("yarn exec", "yarn exec vitest", &["src/a.test.ts > sum > adds"], None),
        ("bun bare", "bun vitest", &["src/a.test.ts > sum > adds"], None),
        ("bun run", "bun run vitest", &["src/a.test.ts > sum > adds"], None),
        ("env starts make, not vitest", "env make vitest run", &["src/a.test.ts > sum > adds"], None),
    ];
    for (case, run, names, expected) in rows {
        assert_eq!(failed_command(&words(run), &strings(names)), expected.map(strings), "{case}");
    }
}
