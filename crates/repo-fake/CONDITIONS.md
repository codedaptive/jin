# repo-fake

Development stand-in. The shared suite in `cjin-repo-contract/tests/` covers `cjin-repo-git`, `repo-fake`.

| Public operation | Condition | Test |
|---|---|---|
| `Repository::head` | `Fake` answers `Ok(None)`; `Fake::failed_read(fault)` answers `Err(fault)` unchanged, and `Ancestors` over it the same; `Headed` answers its commit; each returns the stop when stopped. The third field of `Fake` is `RepoData`, built from revisions by `Default` or `From` with no read fault, so only `failed_read` makes a failed read. | `cjin-repo-contract/tests/head.rs::head_is_the_commit_head_names`, `cjin-repo-contract/tests/head.rs::head_without_a_commit_is_none`, `cjin-repo-contract/tests/head.rs::head_read_that_git_fails_is_an_error_naming_git`, `cjin-repo-contract/tests/stop.rs::repository_reads_distinguish_a_bad_revision_from_a_stop` |
| `Repository::live_set` | The fake answers `Ok(None)` unless stopped, when it returns the stop. | `cjin-repo-contract/tests/live_set.rs::live_set_outside_a_repository_is_none`, `cjin-repo-contract/tests/stop.rs::repository_reads_distinguish_a_bad_revision_from_a_stop` |
| `Repository::files` | Both sets include indexed paths. Only the visible set includes nonignored new files. The ignored set lists each untracked ignored file, those inside an ignored folder one by one, with no folder entry; a tracked file that matches an ignore rule stays in the tracked set only. The fake answers the `Files` it holds. | `cjin-repo-contract/tests/contract.rs::visible_adds_only_unignored_files` |
| `Repository::commit_of` | `Fake` answers `NoCommit`. `Headed` answers its commit for `HEAD` and forwards other revisions. `Ancestors` forwards all revisions. Each answers `Fault` with the stop when stopped. | `cjin-repo-contract/tests/commit_of.rs::commit_of_answers_a_commit_no_commit_a_fault_or_the_stop` |
| `Repository::is_ancestor` | `Ancestors` answers yes only for exact IDs in its set, unless stopped, when it returns the stop. `Fake` and `Headed` keep the default `Ok(false)`. | `cjin-repo-contract/tests/is_ancestor.rs::is_ancestor_answers_head_and_its_ancestors_only` |
