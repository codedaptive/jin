# 0286: Partial receipts, unkept builds, files a run makes, and early faults

- **Date:** 2026-12-27
- **Decided by:** Designer-Jin, answering Orc-Jin (#38698, #38704, #38733, #38779, #38792, #38800, #38804, #38817, #38830, #38848). Bob was away and may overturn it.

## What changed

- **Rule 4.8** says a test or file a partial receipt does not hold is picked where rule 6.4 would pick it with no
  receipt for its node, against `--base`.
- **Rule 7.7** lists the order within the states, keeps a list Ting gives in order, names a partial layer beside a
  late part, and writes each part on one line with its line breaks, carriage returns, tabs and backslashes escaped.
- **Rule 8.6** says the scratch home is made in the temporary folder, and one Jin cannot make there ends the call as
  `no-temp-folder`.
- **Rule 9.1** says the ending an unkept listing outranks includes the build it needs, a failed build included.
- **Rule 10.5** gives `no-progress` to a call a launch passed over ends with nothing saved, as to one the bound ends.
- **Rule 11.8** says a file a traced run made before it read it is no input of that run.
- **Rule 13.1** adds the tool fault `no-temp-folder`.
- **Rule 15.2** says the fault for an unresolvable declaration comes from the answer for the declared paths, met
  when a verb first judges holding, and names those verbs.
- **Rule 15.12** says a feedback line names a path in its key form.

## Why

Builders met each case and the text left it open or read wrong. A repeat after a partial receipt exited 0 with a
test file still broken. A pass-over with nothing saved asked to be repeated when the repeat would do the same. A file
a test wrote and read back kept its test from ever being kept. JSON keys carry no order, so "Ting's order" could
not be built. Setup no longer checks the declarations, and a broken temporary folder stopped every test with no
named fault.

## What it costs

Core picks unheld tests against `--base` under a partial receipt, gates `no-home` at the first judgement of holding,
gives `no-progress` to a pass-over with nothing saved, and drops traced run-made files from a run's inputs; runners
gives `no-temp-folder` from procio, keys feedback paths in the key form, and names a partial layer beside a late part;
edges orders and escapes the Ting wait's parts; cli's rows follow.
