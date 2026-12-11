# checks: the public surface

What this file is: every item `src/lib.rs` exports, with what each promises its caller: what it takes, what it gives,
when it errs and what it never does. Behaviour is the spec's (`docs/spec/SPEC-jin.md`): an entry names the section it
serves and does not restate it. A plain data type promises only its fields. checks reads no files and runs nothing: the
caller gives it the check files' text and a `RepoReader`. Every path in or out is repository-relative and `/`-separated.
Lines and columns count from 1; a column counts characters, not bytes.

## Reading check files (spec s4)

- `CheckFile`: one `jin.toml` as the caller gives it: `path` and its whole `text`.
- `CheckIndex<'a>`: built over the caller's check files; parses each file at most once, on first use, and answers every
  question below from that one parse and line index.
  - `CheckIndex::new(files)`: the index of `files`, in the order given. Parses nothing.
  - `checks(in_repo)`: the sound checks and every problem, by the rules `read_checks` states.
  - `cover_positions(check)`: the line and column of each item of `check`'s `covers` list, at its opening quote, the
    i-th for the i-th `Cover::Paths` entry. Empty for `Cover::Repository` and `Cover::Package`, when no table in the
    check's file has its `id` at the check's line and column, or when the written list's length differs from the
    check's paths.
  - `measure_numbers(check)`: a measure's `MeasureNumber`s in file order (spec s15). Empty for any other kind or when
    no table matches. A check that is not a measure parses nothing.
- `read_checks(files, in_repo)`: the one-shot form of `CheckIndex::checks`. `in_repo(p)` says whether `p` is a file in
  the repository. An id used again, ignoring ASCII case, is one problem naming both places, and the later check is
  dropped; only checks that read without problems claim an id. Checks come in file order, then position.
- `Checked`: `checks` (the sound ones) and `problems` (sorted by file, line, column).
- `Problem`: `file`, `line`, `col`, `what`, `fix`. Prints as `file:line:col  what  fix`, two spaces between.
- `Check`: one check, read and checked. Its fields are the spec s4 keys, normalised: `id`, `file`, `line` and `col` of
  the `id` value, `run`, `kind`, `runner`, `cover`, `starts`, `also`, `outside`, `ignore`, `env`, `caller_env` (the
  names in the order written; not part of the definition), `tools`, `level`, `limit_secs`, `idle_secs`, `results`,
  `broken_when`, `platforms`, `fresh`, `flaky_ok` (spec s9) and `parallel`. It carries no cover positions and no
  measure numbers: `CheckIndex` gives those.
- `env` refusals: a key that is `CCJIN_RUN_TOKEN`, compared without regard to ASCII case, is refused at that key,
  since Jin sets it for each run (spec s11) (`ccjin_run_token` in `env` is set by Jin for each run, fix "remove it
  from env"); a value that is not a string is refused at that value (fix "write it in quotes"). Reading stops at the
  first refused entry. A near name such as `CCJIN_RUN_TOKENS` is accepted.
- `caller_env` refusals, each at the offending entry with its fix: `CCJIN_RUN_TOKEN`, compared without regard to
  ASCII case, since Jin sets it for each run (`Ccjin_Run_Token` in `caller_env` is set by Jin for each run, fix
  "remove it from caller_env"; this message wins over the clash with `env`); a name that is also a key of `env`, compared
  without regard to ASCII case (`model_dir` in `caller_env` is `MODEL_DIR` in `env`, fix "env already sets it;
  remove it from caller_env"); an empty name (fix "write a variable name, or remove the empty entry"); a name holding
  `=` (fix "write the variable name only, without `=` or a value"). A value that is not a list of strings is refused as
  other list fields are. The good names around a refused one are kept.
- `Kind`: `Test` (the default), `Command`, `Drive`, `Measure`, `Model` (spec s4, s10, s15). Drive and model are parsed
  and kept with no behaviour here.
- `kind_word(kind)`: the word the check file and the definition's `kind` line use for it.
- `MeasureNumber`: `name`, `min`, `max`; a number with neither has no limit (spec s15).

## The definition (spec s8, s20 item 3)

- `definition_with_numbers(check, numbers)`: the check's definition as the versioned bytes a receipt key is built from
  (format `tensile-check-definition 2`, laid out in its doc). `numbers` counts only for a measure. TOML key order,
  whitespace and comments cannot change it. Any change to the format comes with a new version number.

## Cover (spec s4, s8)

- `Cover`: `Repository` (the default), `Paths(items)` (paths and globs, normalised, in the order written) or
  `Package(name)` (recorded as written). Whatever the variant, `is_never_covered` paths are never covered.
- `in_cover(path, check, package, pins)`: whether `check` covers `path`. `package` is `package_cover`'s answer (read
  only for `Cover::Package`); `pins` the runner's pinning files. Never a never-covered path or the check's own results
  file; `starts` and `pins` are covered under `Paths` and `Package`.
- `cover_item_covers(item, path)`: whether one `covers` item covers `path`: a path covers itself and what is under it,
  `""` and `"."` the whole repository, a glob what it matches and what is under a folder it matches.
- `glob_matches(pattern, text)`: whole-text match; `*` and `?` never cross a `/`.
- `is_cover_glob(item)`: true when `item` holds `*` or `?`.
- `is_never_covered(path)`: true for `validation/jin` and `.jin` and anything under them, and for every `jin.toml`.
- `is_receipt_folder(path)`: true for `validation/jin` and `.jin`, exactly or anything under them after a `/` (spec s7);
  false for `validation/jinx`, `.jinx`, the same names deeper in the tree, and `jin.toml`. `is_never_covered` uses it.
- `folder_prefixes(path)`: the path cut after each component: `a`, `a/b`, `a/b/c`.

## Package covers (spec s4, s8)

- `RepoReader`: the caller's repository, on disk or a commit tree. `read_file(path)` gives the bytes or `Err(why)`;
  `list_folder(folder)` gives what git sees directly in it, in any order, a submodule as one empty `Folder`.
- `FolderEntry`: `name` (not a path) and `kind`. `EntryKind`: `File`, `Link` (never followed) or `Folder`.
- `resolve_package_cover(check, reader)`: the paths, sorted and unique, a cargo check's `covers = "package"` stands for:
  its package, its path dependencies followed through, and the top's files except `.md` files and `jin.toml`. A
  package at `.` is the whole repository. Never falls back to the whole repository. Pinning files, `also` and `starts`
  are the caller's to add.
- `package_cover(check, reader)`: `resolve_package_cover` with the error as its text.
- `outside_members(check, reader)`: the `Cargo.toml` paths, sorted and unique, of workspace members the run does not
  build and their path dependencies: the manifests cargo reads beside the built packages' own (spec s8, the learning
  run). Empty for a non-cargo runner, no workspace, no members, or a virtual-workspace build. Never gives a list it
  could not work out: a run cargo refuses, or a manifest it cannot read, is an error even with no workspace.
- `CoverError`: why a package cover or proposal could not be worked out; prints as its message.
  `is_read_failure()` is true when the reader failed (the run could not finish, the check file is not at fault); every
  other error is unresolved.
- `MANIFEST_FILE`: `"Cargo.toml"`.

## Runners and launchers (spec s10)

- `runner_from_run(run)`: the runner a command implies (`cargo`, `swift`, `xcodebuild`, `pytest`, `go`, `jest`, `vitest`), read
  through launchers; `None` when nothing matches.
- `program_base_name(word)`: the program a run word names: after the last `/` or `\`, a trailing `.exe`, `.cmd` or
  `.bat` dropped when a stem is left; case kept.
- `Launcher`: one launcher's row: `program`, `subcommand`, `bare_name`, the option lists before and after the
  subcommand, `dash_dash`, `selections`. Data only.
- `LAUNCHERS`: the seven rows in spec s10's order: yarn, bun, poetry, pipenv, pdm, hatch, rye.
- `launcher_for(program)`: the row whose program is exactly the base name `program`, else `None`.

## Proposing a check file

- `propose_check_file_with_also(reader, also)`: a `jin.toml` for the repository's top from the shapes found there
  (`Shape::CargoWorkspace`, then `Shape::Pytest`), with `also` (check id to paths) written per check; glob and
  never-covered paths are left out, unknown ids ignored. Read failures and unresolved manifests are `CoverError`s.
- `Proposal`: `File { shapes, text }` or `NoShape { why }` (one line saying what was looked for).
- `Shape`: `CargoWorkspace` or `Pytest`.
