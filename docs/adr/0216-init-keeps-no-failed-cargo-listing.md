# 0216: init keeps no failed Cargo listing

- **Date:** 2026-12-23
- **Decided by:** Designer-Jin (#23581), on Orc-Jin's #23579 (cli #23569), whose pick (a) stands.

## What changed

- **Rule 9.19.** Removed: `init` keeps a failed Cargo listing so that the next call can say why without building
  again. Rule 9.19 now says that `init` builds Cargo untraced, so a failed Cargo listing it made is never kept, and
  the next `prove` lists that root again.
- **Rule 9.1, wording (#23589, Orc #23585).** A call that ends in a stop names the other stops it met before its last
  line, first met first. That includes each root whose build or listing failed, with that root's own text. Rule 11.6
  already asked for this.

## Why

- **Two rules disagreed, and 11.6 is the one that prevents a false answer.** A failed listing is kept only with the
  reads Jin saw it make (rule 11.6). `init` traces no Cargo build, so it sees no reads. A listing kept without its
  reads cannot tell when it has gone stale. It would go on saying a root cannot be listed after the cause was fixed.
- **The cost is small.** The next `prove` builds and lists the root traced, and it keeps that listing by the usual
  rule.

## What it costs

cli's init-build-stop already builds this. Core reports every failing root, as #23589 asked.
