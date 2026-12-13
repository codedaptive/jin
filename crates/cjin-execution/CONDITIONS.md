# cjin-execution

Logic. Runs prepared commands through the tracer and decides whether an observation can be recorded.

| Public operation | Condition | Test |
|---|---|---|
| `begin, execute` | A build input edited after the start invalidates the result. | `edit_after_begin_refuses_the_result` |
| `execute` | Losing events or changing a member of a listed directory refuses the run. | `lost_event_or_changed_directory_member_refuses_recording` |
| `execute` | Opening an untracked worktree file refuses the run. | `untracked_open_refuses_recording` |
| `execute` | A read already covered by a group stays in that group. Other reads remain direct. | `compilation_members_do_not_repeat_as_read_rows` |
| `execute` | Only protected utilities on the inert list become outside rows. Other reasons and readers refuse. | `only_protected_inert_programs_are_registered_unseen` |
