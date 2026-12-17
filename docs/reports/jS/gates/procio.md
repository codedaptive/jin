# Supplemental procio run

The combined recording stopped after recording 288 of 433 IDs. Its fourth invocation exited 4 after a lost sleep trace and a live child. Ordinary proof exited 3. A separate procio recording with four workers resolved the sleep trace and ran 143 more cases. Its record and ordinary proof both exited 3. Of 202 selected tests, 194 passed, six failed, one timed out, and one remained refused. The existing ignored helper stayed outside the inventory.

| Case | Result |
|---|---|
| run::timeout_kills_a_grandchild_holding_stdout | Launching ps returned Operation not permitted. |
| run_logged::leftover_after_failure_is_stopped_and_exit_code_is_preserved | Launching ps returned Operation not permitted. |
| run_logged::leftover_after_success_is_stopped | Launching ps returned Operation not permitted. |
| run_logged::leftover_ignoring_term_is_killed_after_grace | Launching ps returned Operation not permitted. |
| run_logged::term_ignoring_process_is_killed_after_grace | Launching ps returned Operation not permitted. |
| run_logged::silent_busy_process_is_over_limit_not_hung_and_reports_cpu | CPU measurement was None at run_logged.rs line 421. |
| run_logged::silent_idle_tree_is_hung_and_every_process_is_gone | The isolated run hit its 30-second deadline. |
| run::an_exited_child_stays_unreaped_while_a_grandchild_holds_stdout | The tracer refused a live child. The refusal was retained pending an input change. |

See procio-prove.log and suite-4.log. No test was deleted, skipped or weakened for the sandbox. No socket bind failure appeared in this run.
