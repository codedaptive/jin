# cjin-repo-contract

Development contract. This test-only package exports no library API. The shared suite in `cjin-repo-contract/tests/` covers `cjin-repo-git`, `repo-fake`.

| Public operation | Condition | Test |
|---|---|---|
| `Repository::files` | Both sets include indexed paths. Only the visible set includes nonignored new files. Ignored files are absent. | `visible_adds_only_unignored_files` |
