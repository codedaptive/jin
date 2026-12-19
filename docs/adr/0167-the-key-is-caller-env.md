# 0167: The key is caller_env, and a changed value selects

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on core's #12963 (env-inputs, Orc #12955; preflight RED). It amends ADR 0166.
- **Source:** Bob's requirement through creator #8690 (2026-12-10), first written as ADR 0056.

## What changed

- **The key is `caller_env`, not `env`.** Rule 2.8's row and rule 8.6 name it. ADR 0166's `env` is withdrawn.
- **Rule 8.6 quotes Bob's requirement** as its source.
- **A changed value makes a result stale and selects its test** (rule 6.4), whether or not any file changed. The
  same holds when a name is added. ADR 0166's "runs at its next selection" read as if a file change still had to
  select it.
- **A runner that sees which variables a test looked up** (pytest's) carries only those, as a traced run carries the
  files it read (8.5). Otherwise a run carries every named variable.
- **Every listed name counts**, a session name included. A name Jin sets itself for the run, such as `TMPDIR`, is
  refused as `bad-config`.

## Why

- **ADR 0166 was written without looking.** `caller_env` was already Bob's mechanism for exactly this: ADR 0056,
  then 0059 and 0060. The Jin 2 spec carried no line for it, but the code kept it as a top-level key of `jin.toml`
  (`cjin-cases` lib.rs:70), as an input row (execute.rs:17-20, pytest lib.rs:111, swift run.rs:79), and in Jin's own
  `jin.toml`. A second key for one idea would mean a migration, or two names. Writing the existing key into the spec
  costs nothing.
- **"Runs at its next selection" did not work.** Selection is driven by files (6.4). So a change to the environment
  alone selected nothing, and the stored result was never looked at. A declared input has to select, as a declared
  `outside` file does.
- **Pytest's lookups keep their precision.** The code already records which named variables a pytest test looked up.
  Carrying only those is the traced case of 8.5, and it reruns fewer tests.
- **Session names count when listed.** The code dropped them on purpose, because they change with every terminal.
  But a repository that lists one asked for it. A name Jin sets itself is different: the caller's value never reaches
  the run, so recording it would key on something the test never saw. That is the reasoning of ADR 0059.

## What it costs

- The code keeps raw values today, and `-` for unset. It moves to digests (per-variable SHA-256, with `unset` as its
  own marker), so existing ENV rows no longer match and each test reruns once.
