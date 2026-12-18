# 0090: The store is bounded

- **Date:** 2026-12-18
- **Decided by:** Designer-Jin, on Orc-Jin's request (#11190), from the store lane's reading of Dan's store
  (Coord-store #11189).
- **What was found.** Dan's store grew to 6.3 GB in three days, about 2 GB a day. 5.4 GB of it is the records of what
  each result was built from and seen to read: about 1,490 paths per result, and 87% of them probes of paths that do
  not exist. Nothing ever removed a result or its inputs: 110,515 results for 12,858 tests, up to 95 for one test.

## What changed

Rule 12.5 is new. For each test the store keeps:

- its results on the 5 newest codes it ran on, every run on each of those codes included;
- a plain failure on an older code, until the test passes on a newer code;
- every error and dispute, until `forget` clears it;
- every result that a receipt still in the store rests on.

For each node and level it keeps the receipts on the 5 newest codes they were written on, and every receipt a kept
receipt relied on.

Saving a newer result removes, in the same transaction, the older results that none of these keeps. The result's
output and inputs go with it, and so does every record of inputs that no kept result still uses. Writing a newer
receipt removes the receipts that none of these keeps, and the results only they kept. A removed result or receipt is
a missing one. What Jin keeps of the runners' listings is not bounded.

**Amended the same day,** on the store lane's preflight (Coord-store #11230). The first text kept every failure "until
`forget` clears it", but `forget` never clears a plain failure (rule 9.27), so plain failures were kept for ever. It
kept every result a receipt rests on, but only a failure removes a receipt (rule 4.19), so each new code's receipts
pinned more results. And it did not say whether the stored listings were bounded.

## Why

- **A store with no bound fills a disk.** Under one busy team it grew by gigabytes a day, and every run grew it
  further.
- **Five codes, not one.** One store serves every request folder of a repository on a machine (rule 12.1), at
  different commits. With one code kept, two folders taking turns would each remove the other's results and run
  everything again. The store lane measured that keeping 5 keeps 43% of the inputs, and keeping 1 keeps 10%.
- **A failure is not removed by count alone.** A test with no result that the change does not reach is left alone
  (rule 6.7), so a removed failure lets a folder still on that code hold over it. A removed pass costs one run; a
  removed failure can cost a wrong proof. So a plain failure stays, past the 5 codes, until the test has passed on
  newer code: until then every folder on that code still finds it. Errors and disputes stay until `forget` clears
  them.
- **But not for ever.** Kept for ever, every failure of every red test written first, with its inputs, would grow the
  store again. Once the test has passed on newer code, the failure is pruned like a pass. What that costs: a folder
  still on the old code, more than 5 codes behind, no longer finds the failure. The test runs there again as soon as
  the folder's change reaches it, and the code the folder joins with is newer.
- **Receipts are bounded by the same 5 codes.** A receipt on an older code helps only a folder still on that code,
  which then checks test by test (rule 6.3), as with no receipt. A receipt a kept receipt relied on stays, so a failure
  still removes every receipt that stood on it (rule 4.19).
- **Repeat runs on a kept code stay.** Results of the same code that disagree are a dispute (rule 4.1), so the
  repeats are its evidence.
- **The stored listings are not bounded.** Bounding them would change what a listing answers.
- **A missing result is safe.** It is what a test that never ran has: it runs where it is picked and never holds.
  Nothing can answer from a result that is gone.
- **What is kept with the receipts** is the store lane's proposal, so that a receipt never stands on a result the store
  no longer has.

## What it costs

- A folder whose code is older than a test's 5 newest codes runs that test again once.
- A test that keeps failing on new code, and has not passed since, keeps each of those failures, with its inputs.
- A folder more than 5 codes behind a test that has since been fixed no longer finds that test's old failure.
- The stored listings still grow with each new code.
- The two larger savings are outside this rule. They belong to the persistence kit (one tree for input members) and
  the tracer (what a probe of a missing path records). The store lane named both.
