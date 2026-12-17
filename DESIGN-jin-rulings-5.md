# Jin design: rulings 5 (2026-12-15, after the k5 review)

Part of the design, after rulings 4. Where they differ, these win. Bob may overturn any.

43. **A failure is never filtered away.** A stored failure, error or dispute for the same code answers before any
    selection rule is applied. Ruling 39 only ever spares a test whose stored result is a pass.
44. **`cjin new-test <path> --level <word>`** creates a new test file holding the declaration line in the
    language's comment form, and prints what remains to do and the `prove` command to run after. It refuses when
    the file exists, when the level is not listed, or when the level needs a zone and the path is in none; a test
    of a level above the zones may live outside every zone. `--print` shows the line and the placement check and
    creates nothing. Jin creates a new test file and never changes an existing file.
45. **A declared file with no tests is a mistake.** When a new or changed declared test file is in scope, its
    listing succeeded, and the runner lists no test in it, `prove` refuses (exit 3), names the file and the usual
    causes (not wired into the build, not matched by the collector, every test ignored). This is different from a
    level that has no tests, which holds.
46. **`cjin init` drafts the zone map and tells the reader how to finish it.** With no zones in `jin.toml` it
    writes one zone per build unit (a Cargo package, a Python package). It never changes zones that exist. Every
    run prints, in this order: the map; for each pair of zones, how much one reaches into the other and through
    which files, worst first, saying exactly what was measured; then plain steps: which pairs to consider merging
    and why, how a merge or a split is written in `jin.toml`, what to leave alone, and the command that checks the
    result. A reader who has never seen Jin must be able to act from the output alone. The same input gives the
    same output.
