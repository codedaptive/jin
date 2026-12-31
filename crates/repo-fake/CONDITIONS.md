# repo-fake

Development stand-in. The shared suite in `cjin-repo-contract/tests/` covers `cjin-repo-git`, `repo-fake`.

| Public operation | Condition | Test |
|---|---|---|
| `Repository::head` | `Fake` answers `Ok(None)`, `Headed` its commit, unless stopped, when each returns the stop. | `head_is_the_commit_head_names`, `head_without_a_commit_is_none`, `repository_reads_distinguish_a_bad_revision_from_a_stop` |
| `Repository::live_set` | The fake answers `Ok(None)` unless stopped, when it returns the stop. | `live_set_outside_a_repository_is_none`, `repository_reads_distinguish_a_bad_revision_from_a_stop` |
| `Repository::files` | Both sets include indexed paths. Only the visible set includes nonignored new files. Ignored files are absent. | `visible_adds_only_unignored_files` |
