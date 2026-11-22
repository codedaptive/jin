// The commands are vitest's CLI: `--reporter <name>` or `--reporter=<name>` picks the reporter.

use super::report_command;

fn words(text: &str) -> Vec<String> {
    text.split_whitespace().map(str::to_string).collect()
}

#[test]
fn adds_the_verbose_reporter_to_a_vitest_run_unless_one_is_named() {
    let rows: [(&str, &str, &str); 17] = [
        ("a make target named vitest", "make vitest", "make vitest"),
        ("a just recipe named vitest", "just vitest", "just vitest"),
        ("vitest itself", "vitest run", "vitest run --reporter=verbose"),
        ("pnpm exec", "pnpm exec vitest", "pnpm exec vitest --reporter=verbose"),
        ("yarn has no reader", "yarn vitest", "yarn vitest"),
        ("node runs vitest's file", "node node_modules/.bin/vitest run", "node node_modules/.bin/vitest run --reporter=verbose"),
        ("make target", "make test", "make test"),
        ("npm script", "npm test", "npm test"),
        ("pnpm script", "pnpm test", "pnpm test"),
        ("pnpm may run a script named vitest", "pnpm vitest", "pnpm vitest"),
        ("vitest by its path", "node_modules/.bin/vitest run", "node_modules/.bin/vitest run --reporter=verbose"),
        ("plain npx run", "npx vitest run", "npx vitest run --reporter=verbose"),
        ("plain run with a filter", "vitest run src", "vitest run src --reporter=verbose"),
        ("dot reporter kept", "vitest run --reporter=dot", "vitest run --reporter=dot"),
        ("verbose as its own word kept", "vitest run --reporter verbose", "vitest run --reporter verbose"),
        ("junit reporter kept", "vitest run --reporter=junit", "vitest run --reporter=junit"),
        ("env starts make, not vitest", "env make vitest run", "env make vitest run"),
    ];
    for (case, run, expected) in rows {
        assert_eq!(report_command(&words(run)), words(expected), "{case}");
    }
}
