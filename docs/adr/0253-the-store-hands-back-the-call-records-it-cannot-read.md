# 0253: The store hands back the call records and holds it cannot read

- **Date:** 2026-12-25
- **Decided by:** Designer-Jin. Coord-store asked (#33354, #33392, #33498) while building the naming of damaged call
  records and holds, and Kong held the missing promise; the answers were #33360, #33394 and #33502. Bob was away and
  may overturn it.

## What changed

- **Section 15 gains rule 15.7, from the store to the program.** Once the call's store work is done, every store
  hands back each call record and hold it could not read during the call, once each. Each comes with its kind, what
  names it, and the reason in plain words. The program prints them among the findings, as rule 12.5 asks.
- **What is left out.** A record the call never read is not handed back. That covers a call record removed only for
  falling out of the 20 newest calls.
- **Rule 12.5, one clause.** A hold that cannot say who holds it, such as a folder or commit hold whose name is not
  text, holds nothing, as a hold that cannot say what it holds already did.

## Why

- **The naming crosses a zone boundary.** Rule 12.5 has the call name each unreadable call record and hold. The store
  reads them and the program prints the findings. Without a promise, the program could not rely on getting them, and
  a stand-in could drift from the database. Section 15 holds such promises (ADR 0064, ADR 0230).
- **A stand-in that cannot be damaged hands back nothing.** A store kept in memory has no damaged rows. Its empty
  answer is the true one, and the contract suite proves it alongside the database's rows.
- **A hold must say both what it holds and who holds it.** A hold whose holder cannot be read can never be released
  by that holder's close and never matched to a live folder or branch, so counting it would keep records for good.

## What it costs

The store interface gains one question. The memory stand-in answers it with nothing, and the database answers it with
what its reads met.
