# 0213: A test with no level to run at is held by no receipt

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin (#23389), answering Orc-Jin #23381 on Core's question for fix-forward zmmkmnyz#2. Core's
  pick (a) stands.

## What changed

- **Rules 3.5 and 4.6.** An undeclared test file in no zone, when `levels` has no level above the zones, is named and
  left out. No receipt holds its tests, either complete or partial. Each zone's receipt stands as its own tests make
  it. The output counts these tests as left out, and the exit code does not change. Before this change the text said
  "the receipt is partial".
- **Rule 4.8.** A test left out for a cause that still holds is named again. For this case, it is named as rule 3.5
  says.
- **The feedback row (section 13).** "How many undeclared tests with no level to run at were left out, held by no
  receipt" (3.5, 4.6).
- **Wording only.** The store-read row (section 10) and rule 12.3 now say "up to 300 seconds altogether with the
  first", as rule 7.8 already said.

## Why

- **There was no receipt to make partial.** With no level above the zones, the repository node has no level, so
  nothing writes a receipt for it (`write.rs:95`, rules 2.6 and 2.7). The file belongs to no zone (rule 2.4), so no
  zone receipt covers it. Marking a zone's receipt partial for a file the zone does not hold would make the receipt
  claim less than its tests proved. Inventing a repository receipt to mark partial would claim a level that does not
  exist.
- **Saying it once is enough.** The file is named with the line to add (rule 3.5), and the left-out count shows the
  gap. Like the rest of 3.5's output, this is feedback and never changes the exit code (rule 13.2).

## What it costs

Core's fix-forward zmmkmnyz#2 is built to this. No receipt changes.
