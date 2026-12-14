# cjin

Program. The binary exports no Rust API. The executable test checks the CLI before a repository is opened.

| Public operation | Condition | Test |
|---|---|---|
| `cjin` | Help succeeds. A tool change without a reason exits 3 and explains the flag. | `usage_and_missing_reason_have_distinct_exits` |

## J4 crate map

File counts include Rust sources, build scripts and test files. The test count is the number of test cases defined here.
A zero in an adapter or stand-in means the shared suite exercises it. Each crate links to the condition and test names.

| Crate | Kind | Rust files | Tests |
|---|---|---:|---:|
| [cjin](../cjin/CONDITIONS.md) | Program | 18 | 1 |
| [cjin-cases](../cjin-cases/CONDITIONS.md) | Data | 2 | 2 |
| [cjin-config](../cjin-config/CONDITIONS.md) | Pure logic | 2 | 2 |
| [cjin-depth](../cjin-depth/CONDITIONS.md) | Pure logic | 3 | 3 |
| [cjin-diff](../cjin-diff/CONDITIONS.md) | Pure logic | 2 | 3 |
| [cjin-discovery](../cjin-discovery/CONDITIONS.md) | Logic | 2 | 4 |
| [cjin-evaluator](../cjin-evaluator/CONDITIONS.md) | Implementation | 9 | 6 |
| [cjin-execution](../cjin-execution/CONDITIONS.md) | Logic | 3 | 5 |
| [cjin-feedback](../cjin-feedback/CONDITIONS.md) | Pure logic | 2 | 4 |
| [cjin-limits](../cjin-limits/CONDITIONS.md) | Pure logic | 2 | 1 |
| [cjin-outcome](../cjin-outcome/CONDITIONS.md) | Pure logic | 2 | 2 |
| [cjin-plan](../cjin-plan/CONDITIONS.md) | Logic | 2 | 4 |
| [cjin-repo](../cjin-repo/CONDITIONS.md) | Interface | 1 | 0 |
| [cjin-repo-contract](../cjin-repo-contract/CONDITIONS.md) | Development contract | 1 | 1 |
| [cjin-repo-git](../cjin-repo-git/CONDITIONS.md) | Implementation | 2 | 2 |
| [cjin-report](../cjin-report/CONDITIONS.md) | Pure logic | 3 | 4 |
| [cjin-rows](../cjin-rows/CONDITIONS.md) | Interface | 2 | 2 |
| [cjin-runner](../cjin-runner/CONDITIONS.md) | Interface | 1 | 0 |
| [cjin-runner-cargo](../cjin-runner-cargo/CONDITIONS.md) | Implementation | 12 | 1 |
| [cjin-runner-contract](../cjin-runner-contract/CONDITIONS.md) | Development contract | 3 | 3 |
| [cjin-runner-pytest](../cjin-runner-pytest/CONDITIONS.md) | Implementation | 1 | 0 |
| [cjin-store](../cjin-store/CONDITIONS.md) | Interface | 1 | 0 |
| [cjin-store-contract](../cjin-store-contract/CONDITIONS.md) | Development contract | 3 | 6 |
| [cjin-store-db](../cjin-store-db/CONDITIONS.md) | Implementation | 10 | 2 |
| [cjin-tracer](../cjin-tracer/CONDITIONS.md) | Interface | 1 | 0 |
| [cjin-tracer-contract](../cjin-tracer-contract/CONDITIONS.md) | Development contract | 1 | 2 |
| [cjin-tracer-procio](../cjin-tracer-procio/CONDITIONS.md) | Implementation | 1 | 0 |
| [cjin-tree](../cjin-tree/CONDITIONS.md) | Data | 2 | 1 |
| [repo-fake](../repo-fake/CONDITIONS.md) | Development stand-in | 1 | 0 |
| [runner-fake](../runner-fake/CONDITIONS.md) | Development stand-in | 1 | 0 |
| [store-memory](../store-memory/CONDITIONS.md) | Development stand-in | 3 | 0 |
| [tracer-fake](../tracer-fake/CONDITIONS.md) | Development stand-in | 1 | 0 |

## Hardened programs on macOS

`installed_ccwuji_version_records` runs the installed Wuji through a fixture test and checks the original's registration.
The signing driver builds its fixture outside the trace because macOS protects `codesign` itself.
The driver runs each fixture through cjin. From the checkout root with the worker target set, run

```sh
cargo build --release -p cjin
cargo build -p cjin --example runtime-drive
CJIN_BIN="$CARGO_TARGET_DIR/release/cjin" "$CARGO_TARGET_DIR/debug/examples/runtime-drive"
```

The driver checks both launch forms, substitution records, original bytes, reuse, replacement with the same
size and modification time, and refusals for an unusable cache folder and a still-hardened cached image.
