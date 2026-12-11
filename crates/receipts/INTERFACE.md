# receipts: the public surface

What this file is: every item `src/lib.rs` exports, grouped by module, with what each promises its caller: what it takes,
what it gives, when it errs and what it never does. Behaviour is the spec's (`docs/spec/SPEC-jin.md`): an entry names the
section it serves and does not restate it. A plain data type promises only its fields. Questions about a commit are asked
through ccvcslib. A path inside a receipt or an entry is repo-relative and `/`-separated.

`STORE_DIR` and `MOVED_RESULTS` are listed under store as crate-root constants.

## build (spec s7, guard 4)

- `build_key(build)`: the 32-byte signing key of a build, the same on every machine. Public by design.
- `sign(id, build)`: the build's signature over a receipt id, 64 lowercase hex.
- `signature_valid(receipt)`: true only when the receipt carries a build and a signature and the signature is the one
  that build makes over `receipt.id`. It trusts `receipt.id`; it does not rehash the text.

## cover (spec s4, s8)

- `CoverEntry`: one file, link or submodule by repo-relative path, with its `EntryContent`.
- `EntryContent`: what the hash is taken over: `File`, `Link` or `Submodule`.
  - `EntryContent::file(executable, bytes)`: a file whose git blob id is not known; the id is computed from the bytes.
  - `EntryContent::file_with_id(executable, bytes, id)`: a file whose git blob id the caller supplies (lowercase hex),
    so a checkout that differs from the commit only by git's conversions hashes as the commit does. A file from
    `commit_entries` carries its blob id and empty bytes.
- `CoverRules`: a check's `ignore` patterns and `also` paths. `also` wins over `ignore`.
- `check_cover_rules(check)`: the rules a check declares, as it holds them.
- `check_cover_paths(check, pinning)`: the paths to list a check's entries under, sorted and unique, or `None` for the
  whole repository. A package cover gives `None` here, which can only cover more; it is not resolved.
- `covered_entries(entries, rules)`: the entries the check covers, sorted by path. ccjin's own folders and every
  `jin.toml` are never in it.
- `ignore_matches(pattern, path)`: whether one `ignore` pattern matches a path.
- `is_covered_path(path, rules)`: whether a check with `rules` covers `path`. Never what `checks::is_never_covered`
  names (ccjin's own folders and every `jin.toml`, spec s4); otherwise covered when an `also` path covers it or no
  `ignore` pattern matches it.
- `bytes_digest(entry)`: the digest of an entry's kind and content, the path not included. A change of the executable
  bit alone changes it.
- `entry_digest(entry)`: the digest the covered-code hash uses for one entry. A file's is taken over its git blob id.
  A folder checkout in a SHA-256 repository, or a CRLF checkout the caller gave no id for, does not match its commit's
  digest: that costs a run, never a wrong answer.
- `blob_id_from_reader(reader, len)`: the SHA-1 git blob id (`blob <len>\0` then the bytes, lowercase hex) of the `len`
  bytes a reader gives, as `io::Result<String>`. It streams through a fixed buffer and never holds the bytes whole. A
  reader that gives fewer or more than `len` bytes is `InvalidData`, never a wrong id. It is the one place the blob id
  is computed; `entry_digest` uses it.
- `file_digests(entries, rules)`: each covered entry's path and `entry_digest`.
- `code_hash(entries, rules)`: the covered-code hash. The order the entries arrive in does not change it.
- `code_hash_borrowed(entries, rules)`: `code_hash` over borrowed entries (`&[&CoverEntry]`): the same hash `code_hash`
  gives for the same entries, without copying the entries or their bytes.
- `code_hash_of_digests(digests, rules)`: the covered-code hash from a map of path to entry digest (`file_digests`'
  shape): SHA-256 over `path\0digest\n` for each path the rules cover, in path order. Uncovered paths are left out, so
  it equals `code_hash` on the entries the digests came from, whether or not the map was filtered.

## digest

- `sha256_hex(bytes)`: SHA-256 as 64 lowercase hex.
- `caller_env_hash(value: Option<&[u8]>) -> Option<String>`: what a receipt records for one variable the check names in
  `caller_env`: `None` where it is unset, else the first 16 lowercase hex digits of the SHA-256 of its value's bytes. Set
  and empty hashes the empty bytes, which is not `None`.

## key (spec s8)

- `ReceiptKey`: the covered-code hash and the check's definition hash, lowercase hex; nothing else. The platform and tool
  versions are never part of it.
- `DefinitionHash`: a definition hash as the caller has it, raw bytes or a hex string.
- `KeyError`: `NotHex`, a part of the key that is empty or not hex.
- `make_key(code_hash, definition)`: a key, or `KeyError::NotHex`. Both parts are stored lowercase.
- `check_definition_hash_with_index(check, index)`: the check's definition hash, with a measure's numbers taken from
  `index`, a `checks::CheckIndex` built over the check files the check came from. One index serves many checks, and
  each file is parsed at most once.
- `check_key(entries, check, files)`: the key the check's receipt answers for over `entries`. The check's own results
  file is left out of the code even where `also` names it.

## entries (spec s4, s12)

- `commit_entries(repo, commit, under)`: the covered entries as the commit's tree holds them, sorted by path. It reads
  nothing from the folder. `commit` is an object id: anything else is `EntriesError::Git` before git runs. ccjin's own
  folders and every `jin.toml` are never entries. A file or executable file carries its blob id and empty bytes (its
  digest takes the id only); a link carries its target, read from its blob; a submodule carries its commit with nothing
  uncommitted. Only the links' blobs are read.
- `EntriesError`: why entries could not be read: `Git`, `BadOutput` or `NotUtf8Path`.

## directory (spec s7)

- `check_folder_name(check_id)`: the name of the check's folder under `validation/jin/` and `.jin/receipts/`. It is the
  same on every platform and for every run, and two ids never give the same name but for a 64-bit hash collision.
- `check_dir(repo_root, check_id)`: `<repo_root>/validation/jin/<check_folder_name>`.
- `check_folder_candidates(check_id)`: the folders to read for a check, repo-relative with `/` on every platform, the
  hashed name first, then the raw-id folder when there is one.
- `legacy_check_folder(folder, check_id)`: the raw-id folder beside `folder`, or `None` when the id is not one plain
  name or is already `folder`'s name.
- `test_list_name(hash)`: `tests-<hash>.txt`.
- `read_test_list(repo_root, check_id, hash)`: the names in a check's list, from the first folder that holds it; `None`
  when it is in none, is not UTF-8 or cannot be read.
- `read_directory(repo_root)`: a `DirectoryListing` of every receipt file under `validation/jin/<folder>/`, in path
  order. A file that is not a receipt is listed in `refused`, not dropped; no directory is an empty listing.
- `DirectoryListing`: `receipts` that read back, and `refused` with why each other `*.json` file (not a dotfile) is not a
  receipt.
- `read_directory_heads(repo_root)`: a `DirectoryHeads` of the same files as `read_directory`, in the same order with the
  same refusals, each receipt checked as `read_receipt_file` checks it and kept without `code.files`. One file is held
  whole at a time. A reach member's base receipt is kept whole.
- `DirectoryHeads`: `heads` that read back, and `refused` with why each other `*.json` file `is_json_file` keeps under a
  check's folder is not a receipt.
- `write_atomic(target, bytes, scratch_dir)`: `bytes` at `target` whole or not at all. A write killed before the
  rename leaves nothing at `target`. It writes through the crate-internal `write_atomic_with`, which streams content into
  a temporary file `<pid>-<n>.part` (sync, then rename). `Store::stage_log_path` keeps its copy under the same kind of
  name; `open_store` removes such a file once its process is gone.

## lookup (spec s7, s8, s9, s12, s13)

The candidates are the caller's `StoredReceipt`s (`Store::receipts`). A receipt that a validly signed receipt in the
directory, of the same check, key and platform, names in its `replaces` is not among them: it answers nothing and takes
no part in a dispute, whatever the start times; two that name neither still dispute.

- `Answer`: the receipt that answers and whether it is in the shared directory.
- `CheckRules`: what the check asks of its receipts: `platforms`, `fresh`, `flaky_ok`.
- `check_rules_of(check)`: those rules from the check as declared.
- `Narrowing`: what the caller narrows by (`here`, `max_age_ms`, `now_ms`, `reach_ok`, `flaky_ok`, `build`, `outside`, `caller_env`).
  The default is not a time: a caller that sets `max_age_ms` sets `now_ms` too. `caller_env: Option<BTreeMap<String,
  Option<String>>>`: `None` means not asked. `Some(map)`: each variable the check names now, with its value's hash on this
  machine (`caller_env_hash`); `Some(empty)` for a check that names none. A receipt whose `code.caller_env` differs from
  the map as a whole (names or values) is refused, and as the newest attempt it still hides older ones. Under `here`, a
  receipt from another platform the check names is judged as recorded, whatever its values (spec s8).
- `flaky_counts(rules, narrowing)`: whether a `flaky` verdict counts as proven: the check sets it or the caller asks.
- `narrowed_candidates(candidates, narrowing)`: the candidates the narrowing admits for a check naming no platforms,
  none of them shadowed by a later receipt the narrowing refuses.
- `narrowed_for_platforms(candidates, narrowing, platforms)`: the same for a check that names `platforms`. A receipt
  without a valid build signature is refused even by the default narrowing.
- `CheckAnswer`: the receipt that answers, if one does, and the named platforms still owed a proof.
- `answer_on_platform(candidates, key, rules, platform)`: a `CheckAnswer` for `key`. `fresh` is not applied.
- `newest_counting(candidates, key, rules)`: the newest receipt that counts, whatever its verdict. It applies no dispute
  and no `fresh` rule.
- `reach_answer(candidates, key, rules, base)`: the answer for a `--reach <base>` run; only a reach receipt of that base
  counts, and a whole run's never does.
- `Standing`: where a check stands on one key: the `answer`, the `receipt` that stands, its `age_ms`, whether it
  `counts`, the `missing_platforms`, the `others` and any `dispute`.
- `standing_for_key(candidates, key, rules, narrowing)`: a `Standing`. The check is never `proven` beside a newest
  `failed` receipt of a counted platform.
- `whole_check_receipt(standing, rules, narrowing)`: the receipt the whole check stands on across its named platforms,
  or `None`. `standing.answer` stays this machine's.
- `Dispute`: the receipts of each platform whose counted receipts disagree, oldest first.
- `dispute_for_check(candidates, key, rules)`: the `Dispute` among the receipts that count, or `None`. A pass on one
  platform beside a failure on another is not a dispute.
- `disputed_tests(dispute, ran, skipped)`: the test names a dispute is about, sorted, each once. `ran` and `skipped`
  give a receipt's list and skipped names; a receipt they cannot read passes nothing.
- `unmatched_for_key(candidates, key, here)`: why nothing answers `key` on this machine: the newest whole-run receipt
  and its `Mismatch`, or `None` when none exists or the newest here matches.
- `differing_caller_env(receipt, asked) -> Vec<String>`: the name of each variable whose entry differs between the
  receipt's `code.caller_env` and `asked`, the caller's values: a changed value, unset on one side and set on the other,
  a name the receipt does not record, or one it records that `asked` does not give. Sorted, each name once, never a
  value or hash (spec s8).
- `ChangeKind`: `Added`, `Removed` or `Modified`.
- `FileChange`: a covered path and its `ChangeKind`.
- `changed_since(receipt, entries, rules)`: the covered files that differ from the receipt's record, sorted by path. What
  no check covers is never reported. `receipt` must carry its covered files (a whole receipt, or one built from
  `receipt_files`); a receipt from the store's index or a `ReceiptHead` has none, and every covered file would read as
  added.
- `changed_since_digests(receipt, digests, rules)`: `changed_since` from a map of path to entry digest, without holding
  file contents. It gives the same added, removed and modified list, sorted by path. Uncovered paths in `digests` count
  as absent; paths no check covers (spec s4) are never reported. `receipt` must carry its covered files (a whole
  receipt, or one built from `receipt_files`); a receipt from the store's index or a `ReceiptHead` has none, and every
  covered file would read as added.

## platform (spec s4, s7, s8)

- `current_platform()`: this machine as `<os>-<arch>`.
- `now_ms()`: milliseconds since the Unix epoch, now.
- `Here`: this machine's platform and its tools' versions, as the caller gives them in `Narrowing.here`.
- `UNREADABLE_VERSION`: the word for a tool version that cannot be read. It never matches any version.
- `Mismatch`: what keeps a receipt from answering here: `Platform` or `Tool`.
- `mismatch_of(receipt, here)`: the first mismatch, the platform before the tools, or `None` when the receipt was made
  here. A tool `here` has that the receipt does not record does not matter.

## process

- `process_alive(pid)`: whether that process exists. A process of another user counts as alive. Pid 0 and a pid that is
  not one process give false.

## proof (spec s12, s13)

Each reads from git alone; nothing is read from the folder, written or stored. A receipt that a validly signed receipt
in the commit's directory, of the same check, key and platform, names in its `replaces` answers nothing and takes no
part in a dispute, whatever the start times; two that name neither still dispute.

- `CommitFiles`: a commit's id, its whole tree and its check files.
- `CommitFilesError`: `NoSuchCommit` or `Git`.
- `commit_check_files(repo, rev)`: the commit's `CommitFiles`. A check file is any `jin.toml` that is not a gitlink,
  sorted by path. `rev` naming no commit is `NoSuchCommit`.
- `CommitReader`: a `checks::RepoReader` over one commit's tree. `CommitReader::new(repo, commit)` lists the tree once
  (ids, paths and kinds) and reads no blob; `commit` is an object id, so a name such as `HEAD` is `EntriesError::Git`
  (resolve a name first, for example with `commit_check_files`, whose `CommitFiles::commit` is the id). `read_file`
  reads a blob by its id only when asked and keeps only the blobs it has read; the reader holds none of the tree's
  contents. `read_file` refuses a link with `<path> is not a file`. A gitlink is a folder that lists as empty, not a
  file. It is not `Sync`.
- `CheckProof`: one check at a commit: its key and the receipt that governs it, `None` for unproven.
- `CommitProof`: a commit's checks with their receipts, the problems in its check files and the files it refused.
  `refused`: the commit's files under `validation/jin/` that look like receipts and are not, and each receipt blob
  git cannot read (`ReceiptFileError::Io`, by its repo-relative path). An unreadable receipt blob does not fail the
  proof, so it is never `ProofError::Entries`; the other receipts are still read.
- `ProofError`: `NoSuchCommit`, `Entries`, `Key` or `Package`.
- `PackageProblem`: a package cover that could not be resolved, with the check's place and why.
- `proof_at_commit(repo, rev, pinning)`: the `CommitProof` under each check's own rules and the default narrowing. A
  package cover that cannot be resolved fails the whole proof; it is not skipped.
- `NarrowedProof`: a `CommitProof` and each check's `Standing`, in the same order.
- `proof_at_commit_with(repo, rev, pinning, narrowing)`: the `NarrowedProof` under the caller's narrowing. Each check's
  receipt is `whole_check_receipt`'s.
- `base_receipt_at(repo, base, check, definition_hash, pinning)`: the `Reach` member a `--reach <base>` run carries, or
  `Ok(None)` when the base holds no sound check with `check.id`; when it has no passing whole-run receipt of the check
  from this platform under that definition hash; when a file in one of the check's folders at the base is refused,
  whatever the reason (git cannot read its blob, it is not JSON, its name does not match its text, or it is not a
  receipt's shape), since its newest attempt is unknown; or when the governing receipt's blob cannot be read again. A
  refused file outside the check's folders has no effect. Its `tests` are empty.
- `base_receipt_at_narrowed(repo, base, check, definition_hash, pinning, narrowing)`: the same under `narrowing`'s
  `build` and `flaky_ok`. A base whose newest receipt is not validly build-signed gives `None`, and so does a base with
  a refused file in one of the check's folders, as for `base_receipt_at`.
- `disputed_tests_at_commit(repo, commit, dispute)`: `disputed_tests` read from the commit alone, `commit` an object
  id. A git error, a missing list or an unreadable file gives that receipt nothing.

## receipt (spec s7)

A receipt is never changed. Sealing makes a new one; nothing here edits a file.

- `Receipt`, `FullReceipt`: one receipt; and the receipt with the parts added later (`numbers`, `reproduces`,
  `replaces`, `settles`, `skipped_tests`, `not_counted`). `replaces` holds the ids of the receipts of the same key and
  platform a whole run stands in place of; `settles`, for a run that settled a dispute, the ids of the receipts that
  disagreed, each also in `replaces`; `not_counted` is true when the run's runner found no test results, so the receipt
  says its tests were not counted (spec s7, s10). A `FullReceipt` with none of them (`settles` empty, `not_counted`
  false) has the text, and so the id, of its `Receipt`. With `not_counted` true its text has no `passed`, `failed` or
  `skipped` in `tests`, and both readers read zeros there that no answer may show as a count; `read_receipt_file`
  cannot tell those zeros apart, so an answer that shows counts reads with `read_full_receipt_file`.
  `FullReceipt` derives `Default`: `FullReceipt::default()` is a default `Receipt` with no numbers, no reproduces, no
  replaces, settles or skipped tests, and `not_counted` false, so a caller sets only the parts it has.
- `CheckPart`, `CodePart`, `Outcome`, `TestsPart`, `TimePart`, `LogPart`: the parts of a receipt, by their fields.
  `CodePart.caller_env: BTreeMap<String, Option<String>>`: for each variable the check names in `caller_env`, its value's
  hash (`caller_env_hash`), or `null` where it was unset; never the value. Left out of the text when the check names
  none, so earlier receipts keep their text and id. When present it is part of the text, and so of the signed id (spec s7).
- `log_part_from_path(path) -> io::Result<LogPart>`: the same `chars` (the `String::from_utf8_lossy` character count, one
  U+FFFD per maximal invalid subpart, exact across read boundaries) and `hash` (`sha256_hex` of the bytes) as from the
  whole bytes, read once with each read at most 64 KiB, never held whole.
- `FailingTest`, `Number`, `OutsideEntry`, `OutsideState`, `Reach`, `Repeated`, `ReproducesPart`: members a receipt
  carries, by their fields.
- `Verdict`: the verdict, written by its JSON name. `Broken` is the default.
- `verdict_label(verdict)`: the verdict's name as the spec writes it.
- `verdict_answers(verdict)`: true only for `proven`, `failed` and `flaky`.
- `RunScope`: the kind of run that made a receipt, which decides whether it is shared (spec s7 store table).
- `StoredReceipt`: a receipt with its `RunScope` and whether it is in the shared directory. A receipt from the store's
  index has `code.files` empty; its files come from `receipt_files(&store.receipt_folder(stored), &receipt.id)`.
- `DurationWord`, `Durations`, `TimeAnswer`: what a receipt knows of each of its times.
- `duration_word_text(word)`: the word's JSON text.
- `receipt_times(receipt)`: the wall, CPU and build times as `TimeAnswer`s.
- `key_of(receipt)`: the key the receipt answers for.
- `receipt_text_without_id(receipt)`: the compact JSON text, keys sorted, with `id` and `signature` left out.
- `receipt_id(receipt)`: the first 16 hex of the SHA-256 of that text.
- `SealedReceipt`: a receipt with its id set and the exact text of its file.
- `seal_receipt(receipt)`, `seal_receipt_built(receipt, build)`: a `SealedReceipt`; the second is made by `build` and
  signed. The caller scrubs first, then seals. The sealed receipt equals its read-back.
- `NotFinite`: the name of a number that is NaN or infinite.
- `seal_full_receipt(full)`, `seal_full_receipt_built(full, build)`: as above over a `FullReceipt`. A number, a claim's
  value or a tolerance that is not finite is refused as `NotFinite`, and nothing is sealed.
  A not-counted `FullReceipt` is sealed with zero counts, the zeros its text reads back as, so the sealed receipt equals
  its read-back.
- `ReceiptFileError`: why a file is not a receipt: `Io`, `NotJson`, `NameMismatch` or `BadShape`. Serializable, so the store's
  index keeps a refusal.
  `BadShape` also covers a key repeated in any object of the text, at any depth (the key is named in its detail; such a
  text has no single id), and counts in `tests` that disagree with `not_counted`: one present when it is true, or one
  missing or `null` when it is absent or false.
- `read_receipt_file(path)`, `read_full_receipt_file(path)`: the receipt in one file. The file's name, its `id` and the
  id its text hashes to must agree, or the file is refused as `NameMismatch`. A text that repeats a key in any object is
  refused as `BadShape` before that check. The file's text is parsed once: the receipt, and for a `ReceiptHead` its
  `replaces`, are both read from that one parse; the same holds for each receipt file `read_commit` reads.
- `ReceiptHead`: a receipt read without its covered files: `without_files` (every field but `code.files`, which the read
  empties) and `folder` (where its file was read from). `without_files` is a `Receipt` with `code.files` empty: never
  give it to `changed_since`, `changed_since_digests` or a write; its files come from `receipt_files(folder, id)`.
  `replaces` holds the ids its text names in `replaces`; `Receipt` does not hold them.
- `receipt_files(folder, id)`: the covered files and entry digests of `<folder>/<id>.json`, checked as `read_receipt_file`
  checks it. An id the text does not carry is refused as `NameMismatch`. `folder` is a head's `folder`, or
  `Store::receipt_folder`.

## reproduce (spec s14)

- `DEFAULT_TOLERANCE`: 0.10, as a fraction.
- `verdict_agrees(first, second)`: `proven` and `flaky` agree with each other, `failed` with `failed`, nothing else.
- `number_agrees(first, second, tolerance)`: the same unit and the difference within `tolerance`. Names are not compared.
- `claim_agrees(claim, numbers, tolerance)`: false when `numbers` holds no number of the claim's name.
- `receipt_agrees(first, second, tolerance)`: the verdict agrees and every number of `first` agrees with `second`'s.
- `ran_on_commit_code(code, commit_code)`: true only when the code before and after the run both hash to `commit_code`.
- `reproducible_at_commit(code, commit_code)`: true for a clean folder, else as `ran_on_commit_code`.

## run (spec s11)

- `StagedRunOutput`: what a staged run hands back for publishing: the sealed receipt, its test names, the scope, the
  `StagedLog` it was sealed from (`staged.log`) and the results.
- `RunAnswer`: `Ran` with its receipt and `Published`, or `AnsweredByFirst` with the receipt a waited-for holder made.
- `RunError`: `Io`, `Publish` or `Run`.
- `run_locked_staged(store, check_id, key, narrowing, parallel, interval, on_wait, run)`: `run` under the locks the
  check's `parallel` flag asks for. A parallel check takes only its check's lock (`check_lock_path`), so it never
  waits for another check, and a second run of it waits and is answered by the first's receipt when the key matches. A
  non-parallel check takes the folder's lock, then its check's lock, so non-parallel checks run one at a time and none
  waits for a parallel run of another check. A caller that waited for either lock is answered by the newest receipt
  published meanwhile that the narrowing admits and that answers `key`, and does not run. `run` is given the store, so
  it can stage its log under the locks (`stage_log_path`) and seal from `staged.log`, and its output is kept with
  `publish_staged`. A staged log that is not the receipt's `log` part is refused as `PublishError::LogChanged` and
  nothing is kept. A failed `run` publishes nothing and clears its start mark; a staged copy it dropped stays in `tmp/`
  until the first `open_store` after this process ends. The locks are let go on return.

## lock (spec s11)

The store holds three kinds of lock, taken in this order and never waited for while holding a later one: the folder
lock `.jin/lock` (`Store::lock_path`), each check's lock `.jin/locks/<check folder>` (`Store::check_lock_path`), and
the index lock, internal and innermost.

- `acquire_lock(path, interval, on_wait)`: the run lock at `path`, waiting while another caller holds it and calling
  `on_wait` once per `interval`. The system drops it when the process dies.
- `LockHeld`: the lock and whether the caller waited for it.
- `RunLock`: the held lock; dropping it releases it.

Every locked form in the crate (`run_locked_staged`, `Store::publish_staged_locked`,
`Store::remove_agreeing_locked_parallel`, `Store::write_back_narrowed_locked_parallel`) takes them, when it needs them, the same way: the
folder lock first unless the check is `parallel`, then the check's lock, both let go on return.

## scrub (spec s7)

- `ScrubContext`: what the scrub takes out: the repository root, the host name and the caller's environment values.
- `host_name()`: this machine's host name, or an empty string when the system gives none.
- `machine_label(configured, host_name)`: the configured name, trimmed, else 12 hex of the host name's SHA-256.
- `remove_secrets(text)`: `text` with each run of token characters that looks like a key or token replaced by
  `[removed]`, less a name and its first `=` before a key or token, the text either side kept (`OPENAI=[removed]`,
  `FOO=[removed]`); a JWT's three parts are each replaced, its dots kept; a
  whole PEM private-key block and the value after a secret name are replaced whole. Whitespace and other text are
  unchanged.
- `scrub_text(text, ctx)`: `text` safe to share: a path under the repository root is written from its top, any other
  absolute path, the host name and the context's environment values are replaced by markers, then `remove_secrets`.
- `MESSAGE_LIMIT`: 2000, the most characters a shared message or reason keeps.
- `scrub_message(message, ctx)`: `scrub_text`, then cut to `MESSAGE_LIMIT` characters with `…` after it when longer.
- `scrub_test_name(name)`: the name unchanged, or `secret-<16 hex>` when part of it looks secret; the result still
  compares from run to run.
- `scrub_receipt(receipt, ctx)`: the receipt safe to share. Scrub, then seal.
- `scrub_full_receipt(full, ctx)`: the same with the parts a `FullReceipt` adds.

## store (spec s6, s7, s10, s11)

- `open_store(repo_root)`: the store `<repo_root>/.jin/`, made when missing, with its own `.gitignore`; the repository's
  ignore file is never touched. The index is built again when it is missing, unreadable or of another version; otherwise
  only the directory files whose stamps changed or are racy against the index's `built_at_ns` are read again. An index of
  another version is never read whole. A stamp is a file's size, modification time, change time, device and inode on
  unix; elsewhere there is no stamp, so every load reads every directory file again and a saved index is never used as it is
  while the directory holds a receipt file. The index is saved only when an entry changes (a file, its stamp or outcome,
  a receipt, a refused copy, a replace), never for its build time alone: an open that changes nothing writes nothing
  under `.jin/`. An index that cannot be saved is left as it was and the open answers the same; a later open builds it
  again.
- `STORE_DIR`: `.jin`, the store's folder at the top of the working folder; exported from the crate root so callers can
  use the name rather than spell it.
- `MOVED_RESULTS`: `moved-results`, the store folder that holds the earlier results files moved out of a run's way (spec
  s10); exported from the crate root so callers can use the name rather than spell it.
- `Store`: the local store of one working folder. Its reads answer from the index loaded at `open_store` or the last
  `refresh`.
  - `refresh()`: reads the index again as `open_store` does, reading again only the directory files whose stamps
    changed or are racy. An index that cannot be saved is left as it was on disk and the one read is used all the same.
  - `receipt(id)`, `receipts(check_id)`: a receipt of any check by id, and every receipt known for a check, less those that a
    validly signed directory receipt of the same check, key and platform names in its `replaces`; those stay readable
    by `receipt(id)` and `full_receipt(id)`. A malformed id gives `None`. The directory's entry wins when an id is in
    both. Each receipt has `code.files` empty: never give it
    to `changed_since`, `changed_since_digests` or a write; its files come from `receipt_files`.
  - `full_receipt(id)`: the receipt with its later parts, read from its file. `None` when it no longer reads back.
  - `refused()`: one line for each file in the directory that is not a receipt, naming it from the top of the repository
    and why, as `refused_files` finds them.
  - `refused_files()`: a `ReceiptFileError` for each file in the directory that is not a receipt, from the index without
    reading it: a file stays here until its stamp changes and it is read again. In path order.
  - `refused_copies()`: each store copy under `.jin/receipts/` that is not a receipt, as a `RefusedCopy`. It never answers
    and is reported, whether or not the directory holds the same receipt.
  - `RefusedCopy`: `check_folder` (its folder under `.jin/receipts/`), `id` (its file stem) and `error` (the
    `ReceiptFileError`).
  - `receipt_folder(stored)`: the folder a stored receipt's file is in.
  - `log(id)`: this machine's log, or `None` when there is none or `id` is not a receipt id's form. `id` is never
    joined into a path unchecked.
  - `results(id)`, `test_names(id)`: a run's full results, and its scrubbed test names, sorted and each once. `None`
    when missing, unreadable or, for names, not hashing to the receipt's list.
  - `lock_path()`: the file the folder's run lock is taken on, `.jin/lock`; every non-parallel run takes it.
  - `check_lock_path(check_id)`: the file the check's lock is taken on, `.jin/locks/<check folder>`; every run of the
    check takes it, parallel or not.
  - `mark_start(check_id, key)`, `clear_mark(mark)`, `clear_dead_marks(check_id, key)`, `unfinished(check_id, key)`: the
    start marks of a run that may not finish. `unfinished` is true when a mark's process is gone. A live mark is never
    cleared.
  - `replaced_on_platform(check_id, key, platform)`: the ids of the check's directory receipts under `key` on
    `platform`, oldest first, replaced ones included; a new whole run names them in its `replaces`. Called holding
    the check's lock, after `refresh`.
  - `stage_log_path(log_path) -> io::Result<StagedLog>`: copies the log into the store's `tmp/` in one streaming pass
    that also counts and hashes it, then syncs it. `StagedLog.log` is the `LogPart` of exactly the copy's bytes,
    whatever the file holds afterwards; seal from it. An error is an `io::Error` with the failed call's kind and text,
    wrapping a `StageLogError` that names the side: `Source` when the log at `log_path` cannot be opened or read,
    `Store` when `tmp/` cannot be made or the copy cannot be created, written or synced. On an error the copy is
    removed, or, where that fails, the first `open_store` after its process ends removes it; a staged copy that is
    never published is removed the same way.
  - `publish_staged(sealed, test_names, scope, staged, results)`: keeps a sealed receipt in the store and, when its kind
    allows, in the directory; the log is the staged copy, renamed into `logs/<id>.log` and never copied again. It
    removes the same check's receipts for the platform under another key, and its older unsigned or mismatched ones
    when the new receipt is validly signed; validly signed same-key receipts stay, and the new receipt names them in
    its `replaces` (`share_receipt`: the list, the receipt renamed in, those receipts removed, unnamed lists swept);
    then removes each `<id>.scope` in the check's store folder with no `<id>.json` beside it. `PublishError::ListMismatch`
    when the names do not hash to the receipt's list; nothing is then kept. When `staged.log` is not
    `sealed.receipt.log`, it returns `PublishError::LogChanged { path }` naming the log given, and nothing is kept in
    the store or the directory. On any refusal or failure the staged copy is removed. Any other run is kept in the
    store only. The receipt is kept with scope `Only` when its kind is `Only`, whatever `scope` is passed, with
    `Reach` when its kind is `Reach` and `scope` is `Whole` or `Reach`, else with `scope` as passed; the directory gets
    it only when the kept scope is `Whole` or `Reach`, is its kind, and its verdict is not `not available`. The caller holds the check's lock, and `.jin/lock` for a check that is not parallel. It takes the index
    lock itself around the write to `validation/jin/` and the index update, saved when an entry changed; a save that
    fails, or an index lock that cannot be taken, leaves `index.json` as it was and is not the call's error: the answer and
    both copies are as with the lock free. The store's copy is written log first, then
    `<id>.scope`, then `<id>.json`, then results; if the scope or the receipt cannot be written, the log is removed
    unless `<id>.json` was already kept.
  - `publish_staged_locked(check_id, parallel, interval, on_wait, output) -> Result<Published, PublishLockedError>`:
    `publish_staged` of a `StagedRunOutput`'s parts under the run locks the check's `parallel` flag asks for: the folder
    lock unless `parallel`, then the check's lock, calling `on_wait` once per `interval` while it waits. Once it holds
    them it always reads the index again, then publishes. It is for a run made outside the folder, whose publish alone
    takes the locks. A lock failure never publishes; the staged copy is then removed by the first `open_store`
    after this process ends. The locks are let go on return.
  - `remove_agreeing(check_id, key)`, `remove_agreeing_locked_parallel(check_id, key, parallel, interval, on_wait)`:
    when a newest valid receipt of this platform is kept for `key` and the valid receipts of `key` that answer do not
    dispute, remove the older receipts of the platform, of any key and any scope (`not available` aside), whose build
    signature does not check or, for a reach receipt, whose carried base receipt is not validly signed, and return
    their ids; older valid receipts stay. Then remove the lists in the check's directory folder and its legacy folder
    (both under `validation/jin/`) that no receipt file names. A valid reach receipt and other platforms' receipts
    are never removed. It updates the index only when it removed a receipt or a list, and saves it only when an entry changed. The locked form takes the folder
    lock (unless `parallel`), then the check's lock, and skips them only when nothing would be removed and no unnamed
    list is there.
  - `write_back_narrowed_locked_parallel`: write a store-only whole run's receipt the narrowing admits into the
    directory and answer whether it is there afterwards; a receipt the narrowing refuses, any other kind, or an unknown
    id answers false. A later receipt of the same key on the platform stands over it. The write removes only receipts
    that started before the written one: those under another key, and unsigned or mismatched ones when the written
    receipt is validly signed; same-key valid receipts and newer receipts of any key stay. It takes the folder lock
    (unless `parallel`), then the check's lock, only when there is something to write. The caller answers from the
    receipt only when the answer is true. It saves the index only when an entry changed; a failed save, or an index lock that
    cannot be taken, leaves `index.json` as it was and is not the call's error: the file is still copied, the index is
    updated in memory and the answer is true. A receipt made under other caller values (`Narrowing.caller_env`) is
    refused like any other the narrowing refuses (`narrowing_admits`).
  - `disputed_tests_in_folder(dispute)`: `disputed_tests` read from this folder.
  - `sweep_report(max_age_ms, now_ms)`: removes the store's logs and moved results files older than `max_age_ms` at
    `now_ms`, and nothing else, and returns a `Swept`. Results, receipts, the index, marks and the shared directory are
    never touched. It takes no lock and is safe to repeat. A failure is listed and the rest of the sweep still runs.
- `Swept`: `removed`, the files removed, and `failed`, each thing it could not remove or list. Paths are relative to
  `.jin/` and `/`-separated; `removed` never holds a folder.
- `SweepFailure`: one failed path and why.
- `Published`: whether a publish went into the shared directory and the ids it replaced there.
- `StagedLog`: a log copied into the store's `tmp/` by `stage_log_path`, with its `log` part, waiting for `publish_staged`.
  `path()` is that copy's path, in `tmp/` until `publish_staged` moves it into `logs/<id>.log`; after that nothing is at
  the path.
- `StageLogError`: the side a `stage_log_path` failure is on, as above: `Source(io::Error)` or `Store(io::Error)`.
  The `io::Error` returned carries the inner error's kind and Display, so `{error}` prints the OS text; read the side
  with `error.get_ref().and_then(|inner| inner.downcast_ref::<StageLogError>())`.
- `PublishError`: `Io`, `ListMismatch` or `LogChanged { path }`.
- `PublishLockedError`: `Folder` or `Check` (that run lock could not be taken), each with the `io::Error`; `Publish` with `publish_staged`'s `PublishError`.
- `StartMark`: the mark of one attempt: check, key, process and start time.

## test_names (spec s7)

- `test_list_text(names)`: the list file's text: names sorted, each once, one to a line.
- `test_list_hash(names)`: the first 16 hex of the SHA-256 of that text; the name a receipt gives its list.
- `missing_tests(earlier, now)`: the names in `earlier` not in `now`, scrubbed, sorted, each once.
