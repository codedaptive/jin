# 0206: The base check, where cargo runs, and standing rulings written into the spec

- **Date:** 2026-12-22
- **Decided by:** Designer-Jin, in rulings made as each lane asked (numbers below). The leads built to them from the
  messages; Kong and the lanes asked for the text. Cargo only at a listed root is the Designer's #15890 (2026-12-20),
  which was built on the running line (runners 52415a38) but never written into the spec.

## What changed

- **13.1 usage row:** the base check is `git rev-parse --verify --quiet --end-of-options <rev>^{commit}`, so a
  revision that starts with `-` is asked as a revision (runners #22058, Orc #22069).
- **7.7:** a cut-short later answer is split once, in Jin's Ting adapter, and what still comes back cut short is
  final; a folder a sparse checkout leaves out that Ting has nothing indexed under is passed over (#22131).
- **9.1:** the stop that outranks a tool fault is exit 1's; being told to stop is exit 5, so a tool fault met before
  the signal outranks it (#22175).
- **9.27:** `forget` clears the readable errors and disputes of any key made missing by a record it cannot read, not
  only by the key's own newest (#22361).
- **9.6:** a row answered from a stored result carries its recorded reason, in text and `--json`, as rule 4.24 already
  required (cli #22367).
- **9.4:** `--plan` meets a picked test whose inputs the folder does not hold as `prove` does, and ends as `left-out`
  (exit 4), as rule 4.9 already said (core #22511, Designer #22516; the 9.4 save's message names #22514 in error).
- **11.6:** a failed listing used only for its own call outranks, in that call, any listing kept for the root
  (#22449).
- **11.7:** a tracked lock file gone from the folder is `lock-stale`; an untracked or absent one takes no `--locked`,
  except on `cargo metadata --no-deps` (runners #22438). Jin runs `cargo` only at a listed root, and builds a program a
  test starts from a listed root whose graph holds its package, or not at all (#15890).

- **11.10:** Jin is Cargo's rustc wrapper and routes each compile: a crate whose root source file lies in the
  repository, and Cargo's questions to the compiler, run the compiler itself; any other goes to the caller's wrapper
  (#21958, #21972; runners' premise row #22521: with `RUSTC_WORKSPACE_WRAPPER` empty, a workspace member's compile
  still reached `RUSTC_WRAPPER`, rustc 1.95, record 3097d5eaed8e, so clearing wrappers by membership cannot keep the
  repository's code out of the caller's cache).

## Why

- **Build from the spec, not from messages.** Each item answered one lane; written once in the spec, it binds every
  reader the same way.
- **Cargo only at a listed root.** A cargo call in another folder could build a workspace no root declares, and write
  a lock file where none is tracked: Jin never edits a repository. A program no listed root can build is already a
  case the spec handles safely (rule 11.5: its results cover the whole repository), so no new fault is needed.

## What it costs

Nothing for the items the code already does. Runners' ancestor walk (`packages.rs:14-18`, which can run cargo at an
unlisted folder) is a fix-forward.
