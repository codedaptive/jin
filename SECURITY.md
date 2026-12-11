# Security Policy

Code Chi Jin runs a repository's declared commands on your machine and writes receipts that are committed and
shared. If you find a problem that touches either, please report it privately.

## Security by construction

- **Each run is watched, and stopped whole.** A run that prints nothing while its process tree is idle for 600
  seconds (the check's `idle`) is stopped as hung, and a check's `limit` caps its wall time. When a run ends or is
  stopped, ccjin stops what it started and nothing else.
- **No shell unless the command names one.** `run` is split into words and started directly.
- **`ccjin reproduce` runs apart.** It runs a check again in a clean checkout, with a scratch home and only a short
  list of your variables: `PATH`, the locale, the time zone, the terminal type, your user name and shell, and the
  Rust homes.
- **A committed receipt is scrubbed.** Paths are written from the repository's top; host names, values that look
  like secrets (tokens, keys) and the values that name the person and the machine are removed. Logs and full test
  output stay in the local store `.jin/`, which git ignores.
- **A receipt is never changed.** Its id is a hash of its own text, and `ccjin checks` checks each receipt file's
  name against its text.
- **No network.** ccjin reaches none itself.
- **Releases are signed.** Each release's `checksums.txt` is signed with minisign, and the key is in
  `distribution/minisign.pub`. `install.sh` and `install.ps1` check that signature and the archive's SHA-256 before
  they install anything. The macOS binary is signed and notarized, and the Windows one is signed. The README's
  "Get it" shows how to make both checks by hand.

## What this does not defend against

**A `jin.toml` is code you run.** `ccjin run` and `ccjin learn` run the commands a repository's check files
declare, as you, and `ccjin init` runs the checks it drafts unless you pass `--no-learn`. Read a `jin.toml` you did
not write before you run it, as you would a Makefile.

**A check's own command may do anything you can.** An ordinary run gets your environment whole, your home folder
and every variable in it. ccjin is not a sandbox: a command can read your files and reach the network.

**Scrubbing reads patterns.** A secret in an unusual shape can pass it. Look at a receipt's diff before you push
it, as you would any file.

**A receipt's signature is not a secret.** Each receipt is signed with a key made from the id of the ccjin build
that wrote it, and that id is in the receipt. The signature catches a receipt written by hand or copied
carelessly. It does not stop someone who sets out to forge one. Who may write under `validation/jin/` is your
repository's rule to keep, as for any file, and `ccjin reproduce <receipt>` runs a receipt's check again when you
want more than its word.

## Reporting a vulnerability

**Do not open a public issue for a security problem.**

Report privately through GitHub's
[Report a vulnerability](https://github.com/codedaptive/jin/security/advisories/new) form, or email
<security@codedaptive.com>. Say which part is affected, the output of `ccjin --version` or the commit, your
platform, and the steps to reproduce.

## What to expect

We will acknowledge a report, work the problem privately, and coordinate disclosure once a fix has shipped.

## Supported versions

Only the newest release is supported. Fixes go into the next release.
