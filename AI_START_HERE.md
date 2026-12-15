# Using Jin 2.0 as a coding agent

Use `cjin prove --plan` to see which tests an edit selects and `cjin prove`
to run them. Use `cjin proven` to check whether recorded results already
prove the working tree or a commit.

## Before running repository code

1. Check `cjin --help` and `cjin --version`. The [installation instructions](README.md#install)
   use the Rust workspace's `cjin` package.
2. Read the repository's `jin.toml`. Each `[[runner]]` names the test tool
   and its search directories. Check that the relevant Cargo packages or
   pytest directories are included. For pytest, check which interpreter
   `program` selects.
3. Review the build scripts and tests before working in an unfamiliar
   repository. Even a plan can invoke build tools and collect tests.
4. If this repository needs its first recording on this machine, run
   `cjin prove --record`. Resume an interrupted recording the same way.
   For Cargo and pytest, cases in a file normally share a process during
   recording. Jin reports results for each case.

## Work on a change

- To inspect a file's recorded readers before editing it, run
  `cjin tests-for <file> --json`. The lookup uses the file's current contents.
  An empty result after an edit tells you nothing about earlier contents.
- After editing, use `cjin prove --plan` to preview the selection and the
  reasons. Jin discovers new tests under the configured directories and
  adds them to the list of tests it checks, called the **inventory**.
- Run `cjin prove --json` to prove the working tree. On exit `5`, repeat
  that command. Jin checks the inputs again before each batch.
- To check a commit, use `cjin proven HEAD --json` or replace `HEAD` with
  the intended commit ID. Jin reads the commit's own `jin.toml` and tree,
  then checks machine inputs locally. This command starts no tests.

## Read the report

Use the process exit code to decide what to do next. A successful plan
means Jin computed a selection. Only a completed proof or a successful
`proven` check establishes that every test has an undisputed pass.

| JSON field | How to read it |
| --- | --- |
| `inventory`, `answered`, `ran`, `remaining` | Distinguish reused results from new runs and work still pending. |
| `tests[].test` and `tests[].result_id` | Identify the test and the recorded result. A pending test has a null result ID. |
| `tests[].outcome` and `tests[].why` | Check the outcome and the inputs that caused Jin to select the test. |
| `tests[].message` | Read the diagnostic when a nonpassing result includes output. |
| `refusal`, `findings`, `feedback` | Separate a blocked operation from findings and suggestions about test cost or dependencies. |

## Respond to a nonzero exit

- **1 — unproven.** If a commit lacks matching results, prove the intended
  tree first. For a failure, inspect `cjin show` and fix its cause. Jin
  reuses a matching failure. A skipped test or an error cannot prove a test.
- **3 — refused.** Read the cause. If Jin reports an environment change,
  verify what changed before using
  `cjin prove --tool-changed --because "<reason>"`. A Python package change
  can affect every case using that Python environment.
- **4 — Jin could not answer.** Report the diagnostic and resolve the
  configuration, database or tracing problem before claiming proof.
- **5 — another batch remains.** Repeat the original command with its flags.

Jin calls a result **disputed** when matching runs disagree about whether
a test passed. If you establish that the machine caused an error or dispute,
use `cjin forget <test> --because "<reason>"` with the exact test ID and the
diagnosis. This sets aside all matching results for that test. Run
`cjin prove` again to obtain a new result. Never discard a failure to get a pass.

When handing off, identify the tree or commit checked, the command, the exit
code and any unresolved test IDs or refusals. Keep result IDs for follow-up.
Use `cjin show --gaps` to inspect source files with no recorded readers.

See [how recording works](docs/jJ-recording-spec.md) for file isolation,
environment fingerprints and traced programs, or [contributing](CONTRIBUTING.md)
to work on Jin itself.
