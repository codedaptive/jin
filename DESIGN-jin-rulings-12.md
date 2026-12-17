# Jin design: rulings 12 (2026-12-16, after trial 3 and the k12 review)

Part of the design, after rulings 11. Where they differ, these win. Bob may overturn any.

81. **A test Ting cannot place does not stop the listing** (replaces the refusal in ruling 58). It belongs to its
    test target as a whole: it is selected when any file the target is built from changes. Its level is the level
    every declared test file of that target shares; when they differ, that one test is left out and named, and the
    receipt is partial. Jin says once per run how many tests Ting could not place and that the cause is Ting's
    index, not the repository.
82. **One Swift package per runner root.** `init`, listing, building and `prove` all use the manifest at the
    runner's root. A nested `Package.swift` is a package of its own only when `jin.toml` lists it as a root.
83. **Ruling 75 costs nothing when nothing changed.** Only test files that differ from the base are read, in one
    batch.
84. **Where the declaration goes is said wherever it is asked for:** on the first lines of the file, before any
    code (an attribute such as `#![cfg(unix)]` is code). `init --undeclared` and `new-test` say so. When a file
    holds `codechi:test` text that Ting did not record as a declaration, the refusal says on which line it is and
    that it must come before any code.
85. **A run answered by a receipt says so in its last line:** the tests the receipt holds are counted as answered.
