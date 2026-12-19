# 0036: go's module lookups: which failed lookup is the code's

- Date: 2026-12-09
- Decided by: Designer-Jin, while the owner is away. It answers runners-req113 (Orc-Jin and Coord-runners, #7784 to
  #7800) and Kong's findings qqwnvtkw#2 and #6 on the runners squash (Orc-Jin #7852). It is on the owner's review list,
  and he may reverse it.

## What changed in the spec
- **Section 9, the `broken` row.** "A dependency that would not resolve" now points to section 10 for which of go's
  failed module lookups are the code's.
- **Section 10, a new paragraph, "go's module lookups".**
  - `failed`: the source's 404 or 410, where go cannot find the module providing a package or on a pinned version's
    module error; and an import that the repository's own `-mod=readonly` or `-mod=vendor` forbids go to look up.
  - `broken`: every other failed lookup. That means a transport error, a 5xx, any other status (401, 403, 407, 429),
    every failed `git ls-remote` in direct mode, a 404 included, and every failed lookup in the checksum database,
    whatever its status. The checksum line was added the same day, for Coord-runners' runners-req115 (#7857).
  - go's own network failures are read only after its module error. The reader takes the text after the innermost
    module error, past `verifying module: ` and a toolchain download's `download <version>: `. A line in which a
    test's own code could not look up a host or finish a TLS handshake reads as the test's. This was added the same
    day, for Kong's qqwnvtkw#3 and Nagatha's wkrovsqz#1.
  - A test that prints go's module error word for word is read as go.

## Why
- **What each verdict costs.** `failed` says something about the code and answers later runs. `broken` says nothing
  and runs again (section 9). A false `failed` stands until the code changes. A false `broken` costs one more run.
- **Only 404 and 410 are "not there".** Those are the two statuses go itself reads as "does not exist"
  (`cmd/go/internal/web/api.go:72-74`, go 1.27.3). Any other status, a transport error or a 5xx comes from the
  network, the source or this machine. A proxy that refuses this machine's credentials (401, 403, 407) or asks it to
  wait (429) says nothing about the code. Runners' lead proposed `failed` for these. The section 9 row already calls a
  dependency that would not resolve `broken`.
- **A pinned version.** `<path>@<version>: ` is go's same module error with its version set
  (`golang.org/x/mod/module/module.go:158-166`), so it is read the same way. Runners' lead proposed `failed` for it,
  because it lacks the `module ` wrapper.
- **Direct mode.** When `git ls-remote` fails over http or https, go fetches the repository's address itself and
  reads a 404 or 410 as "not there" (`cmd/go/internal/modfetch/codehost/git.go:274-282`; this is the `git.go:278-281`
  runners cited, in go's source, not Jin's). A host such as GitHub answers 404 alike for a repository that does not
  exist and for a private one this machine may not read, so Jin cannot tell them apart. Over ssh, git prints the same
  for both. ssh's "Connection refused" is the network, which runners' lead had proposed reading as `failed`.
- **The checksum database.** go asks it only about a module it has already fetched (`modfetch/fetch.go:808-836`,
  `cache.go:578-579`). It prints a failed lookup as `<path>@<version>: verifying module: <path>@<version>: <error>`
  (`fetch.go:966-969`, `golang.org/x/mod/sumdb/client.go:216-220`). Its 404 or 410 means the database cannot see
  the module, most often a private one this machine has not named in `GOPRIVATE` or `GONOSUMDB`, a setting of the
  machine. It never means the code asks for a module that does not exist.
- **`-mod=readonly` and `-mod=vendor`.** The repository's own setting forbids the lookup, so the run says the code
  imports what it does not declare.
- **A test that prints go's words.** A run that prints a broken phrase is `broken` (section 20, item 8). Reading a
  module error only inside go's own wrapper keeps that rare.
- **A test's own network line.** "dial tcp: lookup" and "TLS handshake timeout" are words of Go's network library,
  which any test prints when its own code cannot reach a host, and that may be the code's fault, as with an address
  it built wrong. go's own fetches always print inside its module error. That holds for a toolchain download too,
  which prints `download <version>: ` and then the module error (`cmd/go/internal/toolchain/select.go:373`). So the
  module error alone separates go's network failures from a test's.

## Cost
- **go's default `GOPROXY`, `https://proxy.golang.org,direct`,** falls through to direct mode after a 404. It then
  reports direct mode's error ahead of the proxy's (`cmd/go/internal/modfetch/proxy.go:147-183`). So with the
  default, a module that does not exist mostly reads `broken`. It reads `failed` where `GOPROXY` names no `direct`.
- **A private module** that a proxy answers 404 for, where `GOPRIVATE` is not set and no `direct` follows, reads
  `failed`.
- **Other runners are unchanged.** cargo reads "no matching package named" as `broken`, and swift reads
  "Dependencies could not be resolved" the same way. Whether a source's "does not exist" is the code's for every
  runner is a question on the owner's review list. So is whether go's "missing go.sum entry" and "updates to go.mod needed",
  `broken` today, should be `failed`. This ADR changes go only.
