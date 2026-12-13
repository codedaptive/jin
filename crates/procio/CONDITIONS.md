# Nested tracing on macOS

- A traced program can start another `run_traced`. One injected library writes a separate
  per-process report for every active run, from the outermost to the innermost.
- Spawn and exec keep the active folders even when the caller clears its environment.
  Passing the same environment on adds no duplicate. A new run adds its own folder only
  for its process tree. Other inserted libraries keep their order.
- Each layer gets the process starts, program launches, failed execs and path operations.
  Both runs see a file opened only by the child after exec, with its original read kind.
- A direct protected launch keeps both the requested name and Jin's replacement when
  supplied. The run that configured tools checks the replacement. A nested run that did
  not request tools still names the protected program, including `/bin/sh`. A traced
  helper with a start record is never blamed for the protected child.
- A failed report open, short or failed write, unlinked open report, unreadable report
  or malformed record makes that layer incomplete (`ReadLost`). A path that cannot be
  resolved is lost for all layers. A healthy layer continues recording. A missing program
  start still leaves that program unseen.
- Linux and Windows tracing are unchanged.
