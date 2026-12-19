# 0056: A check names the caller's variables that key its receipt

- **Date:** 2026-12-11
- **Decided by:** the owner required it on 2026-12-10, through creator #8690: "a check must be able to name environment
  variables that key its receipt, so a run with different values never reuses one made without them". Designer-Jin
  wrote the mechanics while the owner is away, at Orc-Jin's request #9061, as the first item of M14.

## What changed in the spec

- **Section 4, the check file:** a new field, `caller_env`, a list of variable names. A name also in `env` is refused,
  compared without regard to ASCII case, and so is an empty name or one holding `=`. The `env` row is unchanged.
- **Section 7, the receipt:** a new `caller_env` field. For each name, it holds the first 16 hex digits of the SHA-256
  of the value's bytes, or `null` where the variable was unset. It is left out when the check names none.
- **Section 8, the caller's environment:**
  - `ccjin run` and `ccjin status` count a receipt only where its recorded names are the check's names now and every
    value matches. A run with another value runs again and replaces that receipt.
  - The reply names each variable that differs, never its value.
  - The newest receipt for the platform still governs.
  - `--anywhere` widens to any values.
  - Another named platform is judged whatever values it recorded, and `ccjin proven` does not look at them.
  - A short secret is not named. A folder whose content matters is also named in `outside`.
- **Section 8, what a receipt cannot know:** a variable the check neither sets nor names.
- **Section 11:** the receipt holds no part of the caller's environment except those hashes.
- **Section 14:** `ccjin reproduce` passes the named variables through, and records them.
- **Section 18:** the owner's words, as the rule's source.
- **Section 20:** acceptance item 39.

## Why

Moot's live model tests read `MOOT_COL_SMALL_COREAI_ASSET`, `MOOT_COL_SMALL_TOKENIZER`, `MOOT_COL_SMALL_BUDGET` and
`MOOT_COL_SMALL_ONNX_ASSET` (moot #30480). On 2026-12-11 a live fp16 run with a different model folder was answered
from the first run's receipt and never ran, so a Python project's export receipt was wrong (moot #30705, creator's note to
Designer-Jin). The spec said nothing from the caller's environment keys a receipt, and `env` could not help: it sets a
fixed value, and these values are the caller's, different on every machine.

- **Matched beside the key, not in it.** The key is made only of what is in the repository, so every machine works out
  the same key (section 8). A caller's value is not in the repository. It is handled as the tool versions are (ADR
  0007): recorded in every receipt, compared by the calls that act on this machine, and passed over by
  `ccjin proven`, which reads the commit alone.
- **`ccjin status` looks, unlike `outside`.** `ccjin status` does not look at `outside` inputs, because hashing a
  folder outside the repository costs a read of all of it. Reading a variable costs nothing. A status that called the
  check proven while `ccjin run` would run it again is the wrong green moot hit.
- **Not part of the definition.** Like `outside`, the names stay out of the definition hash, so no receipt made before
  the field changes meaning and the definition header keeps version 2. A receipt made before a name was added records
  no value for it, so `ccjin run` runs the check again all the same.
- **A hash, never the value.** A shared receipt holds no value from the caller's environment (section 7). A
  hash still tells two values apart. A short value can be found from its hash by trying values, so the spec says not
  to name a short secret.
- **Unset is not empty.** A tool can treat a variable that is set and empty differently from one that is not set.
- **A folder keys its name only.** In #30705 the model folder's path changed, and the path is what the value holds. A
  folder whose content changes under the same path needs `outside`, which hashes content. The spec says so beside
  the field, so a reader does not take the name for the content.
- **The newest governs.** As for the tool versions and `outside`, the newest receipt for the platform decides. A
  machine that switches between two values runs the check at each switch. That costs runs and never gives a wrong
  answer.

## What it costs

Every machine with its own paths in these variables runs the check once for itself. That is what the owner asked for. A
receipt made on another machine with other values was never proof of this machine's run.
