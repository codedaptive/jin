# Changelog

## Jin 2.0

Prove only what changed. Jin records the inputs and outcome of each test.
It runs new tests and tests whose inputs changed. Restoring an earlier
version of a file lets Jin reuse results that match those inputs again.

Cargo and pytest record by file. Cases in one file normally run together
and share a list of inputs. Each case keeps its own result.

The command is `cjin`. It has five verbs.

- `prove` records results and runs the tests that still need an answer.
- `proven` checks the working tree or a commit without running tests.
- `tests-for` finds tests that used the current contents of a file.
- `show` explains findings, failures and gaps in the recording.
- `forget` sets aside a test's matching results for a stated reason.
