# 0018: A check sets its idle window with `idle`

- Date: 2026-12-03
- Decided by: Designer-Jin, on Orc-Jin's question, taking Orc-Jin's pick. Section 11 already gave the idle window as
  "600 seconds by default" but named no way to set it. The owner's rule that no zone test takes over 30 minutes (through
  creator, REQUIRED) made the gap matter.

## What changed in the spec
- **Section 4, the field table.** A new field, `idle`: how long a run may print nothing while its whole process tree
  uses under 1% of a CPU before it is `hung`. It takes seconds, or a time such as `"90s"`, `"10m"` or `"2h"`, and
  defaults to 600 seconds. Like `limit`, it is not part of the check's definition, so setting it runs nothing again.
- **Section 11, "No wall-clock limit unless the check sets one".** The window is the check's `idle`, 600 seconds
  unless it sets one.

## Why
Acceptance item 9 proves that a silent, idle run is stopped as `hung` with every process under it gone. With no way to
set the window, it waited a real 615 seconds, and the acceptance step grew past an hour. The other choice was a
variable read only by tests. That would be a setting no user can see, and the spec's "by default" already promised a
setting. A check-file field lets item 9 set `idle = 5` and still prove the whole stop end to end, with real processes.
It also serves a check whose tool goes quiet for a long time while it works.

The window changes when a run is stopped, not what a finished run proves, so it stays out of the definition and out of
the key, as `limit` already does. A hung receipt answers nothing in any case.
