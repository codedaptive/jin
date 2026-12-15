# Ting at e0db391fd

The same 108 cases passed in both modes. Each follow-up proof answered all 108 without launching a test. Both databases passed integrity checks.

| Measurement | 2.0.8 per case | jS per file |
|---|---:|---:|
| Elapsed seconds | 34 | 33 |
| Database bytes | 479,232 | 479,232 |
| Selected cases across 200 commits | 972 | 972 |
| Mean selected per commit | 4.86 | 4.86 |
| Per-case selections missing from jS | | 0 |

The wall times include Cargo builds and discovery. The one-second difference is within the noise of this busy host. Every content, probe and listing edge survived. See `ting-commits.tsv` for each comparison.

After the full workspace hit its Cargo deadline, I made a fresh local sparse checkout at the same revision. The sample comprises `crates/fts-tokens`, `crates/name-segments` and `crates/strip-comments`. The checked-in workspace wildcard picks those three members. Offline Cargo metadata pruned the temporary checkout's lockfile to their dependencies. Both versions used the identical checkout, sources, generated lock and Git history, with separate empty state directories and a shared Cargo target. The original Ting checkout was untouched.
