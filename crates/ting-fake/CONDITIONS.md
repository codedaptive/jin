# ting-fake

The shared suite is in `cjin-ting-contract`.

| Public operation | Condition | Test |
| --- | --- | --- |
| `test_files` | Lists declared and path-only tests in order | `cjin-ting-contract/tests/contract.rs::both_answer_the_same_questions` |
| `reach` | Combines changes, retains only uncertainty without a certain path, and handles unknown or empty changes | `cjin-ting-contract/tests/contract.rs::both_answer_the_same_questions` |
| `passage` | An unknown route is indeterminate | `cjin-ting-contract/tests/contract.rs::both_answer_the_same_questions` |
| `passage` | A known bypass belongs to the specified zone | `cjin-ting-contract/tests/contract.rs::both_answer_the_same_questions` |
| `declared` | Answers from its declarations by name | `cjin-ting-contract/tests/contract.rs::both_answer_the_same_questions` |
| `test_listing`, `test_files` | `Fake` lists its files with no stale paths. `WithStale` adds its supplied paths only to `test_listing`; `test_files` still gives the files alone. `Unready` passes its reason through. | `cjin-ting-contract/tests/contract.rs::both_answer_the_same_questions`, `cjin-ting-contract/tests/contract.rs::test_listing_hands_stale_files_up_without_changing_test_files` |
| `declared_all`, `mentioned_all` | `Unready` returns the given `CutShort` reason for both questions. | `cjin-ting-contract/tests/contract.rs::later_failures_and_cut_short_are_not_ready` |
