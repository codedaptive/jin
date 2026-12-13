# cjin-plan

Logic. Planning uses the store interface and a caller-supplied row evaluator. Tests supply store-memory.

| Public operation | Condition | Test |
|---|---|---|
| `answer_of` | Empty observations give no answer. A pass with failure or error disputes the result. Failure beats error and the final ID is kept. | `disputes_and_outcome_precedence` |
| `plan` | New tests receive the default estimate. Declaration-only changes retain the last duration and request an environment batch. | `new_and_changed_tests_keep_reasons_and_estimates` |
| `plan` | Matching keys contribute to one answer. A mismatched observation cannot cause a dispute. | `only_matching_keys_can_dispute` |
| `recheck_answers` | Fresh observations expose a dispute. Edited inputs invalidate the answer. | `recheck_refreshes_disputes_and_rejects_edited_inputs` |
