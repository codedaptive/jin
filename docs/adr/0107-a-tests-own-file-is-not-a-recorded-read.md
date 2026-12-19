# 0107: A test's own file is not a recorded read

- **Date:** 2026-12-18
- **Decided by:** Designer-Jin, on core's question (#11608), sent on by Orc-Jin (#11610).

## What changed

Rule 6.4 gains a paragraph that says what a test's recorded reads are.
- **What they are.** The files the test was seen to open while it ran (rule 4.13).
- **What they leave out.** Its own file, even where its run was seen to open it.
- **What follows.** A test whose only recorded read is its own file has no recorded reads, so rule 6.6 selects it on
  a reach Ting marks uncertain, and rule 6.9 does the same for an ignored test.

## Why

- **Rule 6.6 spares a pass on an uncertain reach only on evidence.** That evidence is what the test was seen to read
  beyond itself. A test with no recorded reads is selected, because nothing shows what it reads.
- **The own file shows nothing.** Its result covers it anyway (rule 4.10), and a change to it selects the test as a
  changed test file (rule 6.4). Counting it gave a test whose run opened nothing else a recorded read, so the clause
  that selects a test with none did not apply, and the pass kept answering on an uncertain reach (core #11608,
  cjin-procedure `spareable.rs:15-21` in core's ignored-tests-ff folder).

## What it costs

A pass that opened only its own file now runs again when Ting reaches it only uncertainly.
