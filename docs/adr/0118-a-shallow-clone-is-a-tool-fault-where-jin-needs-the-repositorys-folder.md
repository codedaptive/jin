# 0118: A shallow clone is a tool fault where Jin needs the repository's folder

- **Date:** 2026-12-18
- **Decided by:** Designer-Jin, on edges' question (#11821), sent on by Orc-Jin (#11832). This takes edges' pick, a
  `shallow-clone` row, and narrows it to the calls that need the repository's folder.

## What changed

- **Rule 12.1.** A shallow clone does not hold the repository's first commit, so Jin cannot tell which folder of the
  state folder is the repository's. A call that needs that folder ends as a tool fault, `shallow-clone`. A call that
  needs neither the database nor a test build folder, such as `new-test`, goes on.
- **Rule 13.1.** The reason table gains `shallow-clone`, with the slower path `git fetch --unshallow`, then the same
  command.

## Why

- **The folder is named by the first commit.** The repository's folder of the state folder holds its database (rule
  12.1) and its test build folders (rule 11.7). A shallow clone does not hold the first commit that names it.
- **Naming it by another commit splits the repository.** The oldest commit a shallow clone holds is not the
  repository's first. A folder named by it would give one repository a second database and second build folders,
  and a new pair each time the clone deepens. Rule 12.1 gives a repository one database per machine.
- **Jin cannot go around it under the rules as they stand.** Rule 12.3 lets the tests run fresh when the store
  cannot be used, but no rule gives the test builds another place. So it is a tool fault (rule 13.1). It is not one
  of rule 12.3's cases, because Jin cannot tell which store is its own.
- **A row, not `internal`.** The `internal` slower path is to run the tests without Jin. The real slower path is one
  command, and rule 13.1 asks for it written out in full.
- **`new-test` needs neither folder.** Rule 13.1 makes a tool fault only of what Jin cannot go around.

## What it costs

In a shallow clone, such as a CI checkout of one commit, every call that needs the database or a test build ends as
a tool fault until the clone is made whole. Going around it instead would mean a call with no database that builds
from nothing in a folder of its own. That is a new rule, left for the owner.
