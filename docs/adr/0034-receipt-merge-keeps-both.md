# 0034: Receipts merge as binary, and a receipt rename conflict keeps both new receipts

- Date: 2026-12-09
- Decided by: the owner (question J-RECEIPT-MERGE, option (a), relayed by creator #7630), from Orc-Jin's finding #6875.
  The owner put it first, to be released: the receipt conflicts cost about thirty rebuilds by hand in one night across the
  fleet. The rule for a repository that already holds the earlier line (replace it in place) is Orc-Jin's pick
  (#7632), taken by Designer-Jin while the owner was away.

## What changed in the spec
- **Section 4, the check file, and section 7, "Out of review".** The line `ccjin init` adds to `.gitattributes` is
  now `validation/jin/** -diff merge=binary`. It was `validation/jin/** -diff`. Where `.gitattributes` holds a line
  equal to that earlier one, `ccjin init` puts the new line in its place; otherwise it adds the new line; every other
  line is left as it is (Orc-Jin #7632). So running `ccjin init` again brings an existing repository up to date, and
  a line someone wrote with more on it is theirs and stays.
- **Section 7, "Parallel work merges without conflicting text"** (the heading said "without conflict"). Git can
  report a conflict where two branches each replaced the same receipt, reading the old file as renamed two ways. It
  is resolved by keeping both new receipts, each with the text its own side wrote, and leaving out the one both
  replaced. A file a text merge damaged anyway is not a receipt (ADR 0035).
- **Section 20, acceptance item 19.** The merge case now includes two branches that replaced the same receipt.

## Why
- **The conflict is real.** A whole run removes the receipt it replaces under another key and writes its own under a
  new name. Two branches that each do so delete one file and each add another, mostly the same text, so git's rename
  detection reads both as renames of the deleted file and reports a conflict. Rename detection can then merge the two
  receipts' text into one file. That file matches neither name, so it is not a receipt, and every receipt in that
  check's folder is in doubt until someone rebuilds it by hand.
- **`merge=binary`.** It stops git writing a text merge into a receipt. A receipt is never edited, so no merge of two
  receipts' text can ever be right.
- **Keep both.** Each new receipt is a whole, signed record of a run that happened. Keeping both loses nothing, and
  the rules already in section 7 decide which stands: the newer where they agree, a dispute where one passed and one
  failed on the same platform, each platform's newest across platforms. Keeping one would drop a run's evidence. Both
  replaced the old one, so it stays out.
- **Who resolves.** Jin never commits or merges. The line tells whoever merges (a person, Wuji, a landing script)
  what the right result is.
