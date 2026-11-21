// Each text is what vitest prints after a status mark or `FAIL`, colour stripped: the plain rows are written from
// vitest 4.1.12's reporter source (verbose line, project label `|name|` without colour, ` TS ` typecheck label,
// `:line:col` with includeTaskLocation); the `engine` row follows the real recorded 4.1.11 FAIL lines
// of samples/failed_default.txt, with shorter names.

use super::test_name::test_name;

#[test]
fn the_name_is_the_file_then_suites_and_test() {
    let rows: [(&str, Option<&str>); 9] = [
        ("src/sum.test.ts > sum > adds 1 + 2 = 3", Some("src/sum.test.ts > sum > adds 1 + 2 = 3")),
        (" src/sum.test.ts > adds", Some("src/sum.test.ts > adds")),
        (
            "  engine  __tests__/parse-deadline.test.ts > the CLI finishes > init exits (wasm)",
            Some("__tests__/parse-deadline.test.ts > the CLI finishes > init exits (wasm)"),
        ),
        ("|engine| src/clock.test.ts > clock > ticks", Some("src/clock.test.ts > clock > ticks")),
        (" TS  src/types.test-d.ts > types > infers", Some("src/types.test-d.ts > types > infers")),
        ("src/clock.test.ts:12:3 > clock > waits 5ms", Some("src/clock.test.ts > clock > waits 5ms")),
        ("src/a:b.test.ts > keeps a colon that is no place", Some("src/a:b.test.ts > keeps a colon that is no place")),
        ("__tests__/ui-map-model.test.ts (28 tests) 32ms", None),
        ("src/broken.test.ts [ src/broken.test.ts ]", None),
    ];
    for (text, expected) in rows {
        assert_eq!(test_name(text).as_deref(), expected, "{text}");
    }
}
