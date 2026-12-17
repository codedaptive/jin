# Security Policy

Code Chi Jin runs build tools and tests under your account. Use `cjin`
only in repositories you trust.

## Before running Jin

Review `jin.toml`, build scripts, dependencies and tests. A Cargo build can
execute build scripts. Pytest can import code while collecting tests.

Jin traces what tests read so it can select them after a later edit. Tracing
does not isolate untrusted code. A program you run can access files and the
network with your permissions.

## Stored results

Jin keeps results and receipts in its database, outside the repository's
tree. Protect the database and its directory from untrusted writers. Saved failure output can contain
private paths or secrets. Review output from `cjin show` and JSON reports
before sharing them.

## Release downloads

Review the installer before running it. Both installers verify the minisign
signature on `checksums.txt` with the embedded key and check the archive's
SHA-256 before extraction. The public key is in
[distribution/minisign.pub](distribution/minisign.pub). If minisign is
missing, the installers check a pinned hash before using a downloaded copy.

On macOS, `install.sh` checks the Developer ID team and Gatekeeper's
assessment. On Windows, `install.ps1` checks the Authenticode signature
on `cjin.exe`. Stop if verification fails.

## Reporting a vulnerability

**Do not open a public issue for a security problem.**

Report privately through GitHub's
[Report a vulnerability](https://github.com/codedaptive/jin/security/advisories/new) form, or email
<security@codedaptive.com>. Say which part is affected, the output of `cjin --version` or the commit, your
platform, and the steps to reproduce.

## What to expect

We will acknowledge a report, work the problem privately, and coordinate disclosure once a fix has shipped.

## Supported versions

Only the newest release is supported. Fixes go into the next release.
