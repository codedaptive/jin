# Jin design: rulings 7 (2026-12-15, order k8)

Part of the design, after rulings 6. Where they differ, these win. Bob may overturn any.

54. **The rebuilt Jin is never narrower than Jin 1.** It runs Cargo, pytest and Swift now. Other languages are
    added one at a time later, each as a complete runner that passes the runner contract suite and a fixture
    repository in its language.
55. **`init` lists the test files that carry no declaration,** each with the exact line it needs, in a form a
    script can apply (`<path>\t<line>`, one per file, under `--undeclared`). The level it proposes comes from what
    the test was measured to use: only its own zone, or other zones. Jin still changes no existing file.

56. **Tests that sit beside the code, not inside it.** Many layouts keep tests in a folder of their own (`tests/`
    next to `src/`). `init` puts each such test file in the zone of the one build unit it was measured to use, by
    adding its path to that zone; a test file that uses several units is left outside the zones and proposed at a
    level above them. A test that declares a zone level and lies in no zone is refused by `prove`, naming the file
    and the two fixes: add its path to a zone, or declare a higher level.
