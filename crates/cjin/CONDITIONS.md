# cjin

Program. The binary exports no Rust API. The executable test checks the CLI before a repository is opened.

| Public operation | Condition | Test |
|---|---|---|
| `cjin` | Help succeeds. | `version_and_help_identify_the_cargo_release` |
| `cjin prove --level` | A missing level word exits 3 and explains the flag. | `level_without_a_word_is_refused` |
| `cjin prove --base` | A missing revision exits 3 and explains the flag; `--base --plan` is that refusal and runs nothing. | `base_without_a_revision_is_refused_and_runs_nothing` |
| `cjin forget` | Clears an error or a dispute on the tree; a pass or a plain failure is kept and exits 3. | `forget::forget_clears_an_error_or_a_dispute_and_never_a_pass_or_a_failure` |
| `cjin prove --level` | Only the roots of the level are listed; a root with no level is refused by name before any listing. | `level::level_lists_only_its_roots_and_refuses_a_root_with_no_level` |

## J4 crate map

File counts include Rust sources, build scripts and test files. The test count is the number of test cases defined here.
A zero in an adapter or stand-in means the shared suite exercises it. Each crate links to the condition and test names.

| Crate | Kind | Rust files | Tests |
|---|---|---:|---:|
| [cjin](../cjin/CONDITIONS.md) | Program | 18 | 1 |
| [cjin-cases](../cjin-cases/CONDITIONS.md) | Data | 4 | 2 |
| [cjin-config](../cjin-config/CONDITIONS.md) | Pure logic | 5 | 8 |
| [cjin-diff](../cjin-diff/CONDITIONS.md) | Pure logic | 2 | 3 |
| [cjin-discovery](../cjin-discovery/CONDITIONS.md) | Logic | 2 | 4 |
| [cjin-evaluator](../cjin-evaluator/CONDITIONS.md) | Implementation | 12 | 16 |
| [cjin-execution](../cjin-execution/CONDITIONS.md) | Logic | 3 | 5 |
| [cjin-feedback](../cjin-feedback/CONDITIONS.md) | Pure logic | 2 | 4 |
| [cjin-limits](../cjin-limits/CONDITIONS.md) | Pure logic | 2 | 1 |
| [cjin-outcome](../cjin-outcome/CONDITIONS.md) | Pure logic | 2 | 2 |
| [cjin-plan](../cjin-plan/CONDITIONS.md) | Logic | 2 | 4 |
| [cjin-receipt](../cjin-receipt/CONDITIONS.md) | Pure logic | 6 | 2 |
| [cjin-nodes](../cjin-nodes/CONDITIONS.md) | Pure logic | 6 | 5 |
| [cjin-repo](../cjin-repo/CONDITIONS.md) | Interface | 2 | 0 |
| [cjin-repo-contract](../cjin-repo-contract/CONDITIONS.md) | Development contract | 1 | 2 |
| [cjin-repo-git](../cjin-repo-git/CONDITIONS.md) | Implementation | 3 | 2 |
| [cjin-report](../cjin-report/CONDITIONS.md) | Pure logic | 3 | 4 |
| [cjin-rows](../cjin-rows/CONDITIONS.md) | Interface | 4 | 5 |
| [cjin-runner](../cjin-runner/CONDITIONS.md) | Interface | 1 | 0 |
| [cjin-runner-cargo](../cjin-runner-cargo/CONDITIONS.md) | Implementation | 12 | 1 |
| [cjin-runner-contract](../cjin-runner-contract/CONDITIONS.md) | Development contract | 3 | 3 |
| [cjin-runner-pytest](../cjin-runner-pytest/CONDITIONS.md) | Implementation | 1 | 0 |
| [cjin-store](../cjin-store/CONDITIONS.md) | Interface | 2 | 0 |
| [cjin-store-contract](../cjin-store-contract/CONDITIONS.md) | Development contract | 5 | 19 |
| [cjin-store-db](../cjin-store-db/CONDITIONS.md) | Implementation | 14 | 3 |
| [cjin-ting](../cjin-ting/CONDITIONS.md) | Interface | 6 | 0 |
| [cjin-ting-cli](../cjin-ting-cli/CONDITIONS.md) | Implementation | 8 | 2 |
| [cjin-ting-contract](../cjin-ting-contract/CONDITIONS.md) | Development contract | 1 | 4 |
| [cjin-tracer](../cjin-tracer/CONDITIONS.md) | Interface | 1 | 0 |
| [cjin-tracer-contract](../cjin-tracer-contract/CONDITIONS.md) | Development contract | 1 | 2 |
| [cjin-tracer-procio](../cjin-tracer-procio/CONDITIONS.md) | Implementation | 1 | 0 |
| [cjin-tree](../cjin-tree/CONDITIONS.md) | Data | 2 | 1 |
| [repo-fake](../repo-fake/CONDITIONS.md) | Development stand-in | 1 | 0 |
| [runner-fake](../runner-fake/CONDITIONS.md) | Development stand-in | 1 | 0 |
| [store-memory](../store-memory/CONDITIONS.md) | Development stand-in | 4 | 0 |
| [ting-fake](../ting-fake/CONDITIONS.md) | Development stand-in | 2 | 0 |
| [tracer-fake](../tracer-fake/CONDITIONS.md) | Development stand-in | 1 | 0 |

## Hardened programs on macOS

The build script signs the test programs before tracing begins. The JSON tests in `runtime_drive` launch them
by name, full path and interpreter line. They check the recorded original, unchanged installed bytes, answer
reuse and replacement at the same size and modification time. The refusal cases check the program name and
cause, no registration and EPERM from the launch. They cover a blocked cache, a still-hardened or altered
image, entitlements and both forms of location-dependent load commands.
