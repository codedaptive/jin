# 0190: A test whose file is not in this folder is dropped

- **Date:** 2026-12-19
- **Decided by:** Designer-Jin, on core's #13462 (cross-folder listing, Orc #13428 and #13433; Kong sev 1 on
  8aae6716). It keeps core's fix as built. It does not take core's history check.

## What changed

- **Rule 6.8** gains a paragraph. A picked id whose test file is not in this folder is dropped and named once with
  its missing file. No stored failure, error or dispute judges it, nothing is stored for it, and nothing is picked in
  its place. It makes no difference whether the file was never in this folder or was deleted here.

## Why

- **Rule 4.18 answers only for the same code.** A stored failure judges a test only where the code it ran against is
  here. A test with no file in this folder has no code here, whatever another folder recorded. Kong read 6.8's last
  sentence as applying to it. That sentence is about a test 6.8 calls gone, one whose file is still there.
- **Deleting a test removes it.** The acceptance row `removed_test_leaves_the_inventory` shows it for a test that
  passed, and a stored failure is no reason to keep a test the developer removed. A history
  check would treat a test deleted here differently from one that was never here, and keep failing a call over a
  test the developer removed. It would also cost a walk of git's history, and folders that share a store often
  share that history, so the check would not separate them anyway.
- **The stranded test is untouched.** `deleted_source_names_the_stranded_test` deletes the code a test uses, not the
  test. The test's file is still there, its build fails, and rule 11.6 names it with exit 1.

## What it costs

Nothing beyond core's fix.
