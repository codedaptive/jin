# 0039: where go prints its module error, and a toolchain go could not download

- Date: 2026-12-09
- Decided by: Designer-Jin, while the owner is away. It answers Kong's kzlytssp#8 (Orc-Jin #7951), runners' questions on
  topryylx (Orc-Jin #7995), and Kong's kzlytssp#9 and nlulkllk#1 (Orc-Jin #7999). It is on the owner's review list, and he
  may reverse it.

## What changed in the spec
- **Section 10, "go's module lookups": where go prints its module error.** go prints it after `go: `, a file
  position, `pattern <pattern>: `, or the package path that starts a tab-led line of an import chain. It also prints
  it at the start of a tab-led line of a requirement chain, under `<path>@<version> requires`, and on the line under
  `go test`'s `# <pattern>` header. The reader reads it in each of those places. A module error anywhere else, such as
  at the start of a line in a test's own output, belongs to that test. This replaced ADR 0036's "a test that prints
  go's module error word for word is read as go", which named no place.
- **The same paragraph: a replaced module.** Where a `replace` line puts another module or a folder in a module's
  place, go prints `<path>@<version> (replaced by <replacement>): `. That is read as the pinned form.
- **The same paragraph: a toolchain.** A toolchain go could not download is `broken`, whatever the status. The text
  had said "`broken`, as a module is", which could be read as making the source's 404 or 410 on a toolchain's pinned
  version `failed`.

## Why
- **The places and the replaced form decide nothing new.** ADR 0036 made every failed lookup `broken` except a
  source's 404 or 410, wherever go prints it. Orc-Jin proposed naming three prefixes as the only places. That would
  have left some of go's own lines unread, so a 503 on them read `failed`, and a false `failed` answers later runs.
  go 1.27.3's source shows the other places:
  - a requirement chain (`cmd/go/internal/mvs/errors.go:68-100`);
  - the line under `# <pattern>` (`modload/load.go:304-316`, `load/pkg.go:463-480`, `test/test.go:1022-1028`);
  - `pattern <pattern>: ` (`search/search.go:82-87`);
  - the replaced form (`mvs/errors.go:93-96`).
- **What is left out.** The spec names no `updating to` chain level, because no go command prints one: only
  `mvs.Upgrade` and `mvs.UpgradeAll` set it (`mvs/mvs.go:274-316`), and nothing calls them. The module graph's own
  error passes no upgrade (`modload/buildlist.go:520-529`). go prints the plain `module <path>: ` at the start of no
  line, so a module error at the start of a test's own line is the test's.
- **A toolchain.** go asks for a toolchain as the module `golang.org/toolchain` at a version that names this
  machine's platform, `v0.0.1-<version>.<os>-<arch>` (`toolchain/select.go:360-363`). go reads the source's 404 or
  410 for it as "not there" (`web/api.go:72-74`) and prints `download <version> for <os>/<arch>: toolchain not
  available`, with no module error (`select.go:366-371`). So a 404 there cannot tell a toolchain the code names
  wrongly from one the source does not keep for this machine, such as a mirror that keeps no toolchains. Where Jin
  cannot tell the code's fault from the machine's, the lookup is `broken`, as in direct mode (ADR 0036). ADR 0036
  says a toolchain download "prints `download <version>: ` and then the module error" (`select.go:373`). That holds
  for every failure except those two statuses.

## Cost
- A go.mod that names a toolchain that does not exist reads `broken`, not `failed`, so it runs again on every call
  until the go.mod is fixed. Its reason is go's line, which says the toolchain is not available.
