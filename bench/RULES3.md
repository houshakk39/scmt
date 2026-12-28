# Round 3, frozen before the new projects were opened (2026-12-24)

Question: as in round 2, can a reader trust a `callers` answer? The 7 round 2 projects are development projects now.
Old = the round 2 version (commit 8f60638 plus the `batch` command). New = commit 3c4c1db. No change to SCMT between
this file and the run.

Held out, chosen by name and size only, code not opened: Rust roxmltree 0.21.3, plist 1.11.0, handlebars 6.3.0, png 0.18.1;
Python bs4, pexpect, soupsieve, watchdog. A project whose key cannot be built is dropped and named.

Other operating systems (new in this round, decided before the run)
Pyright reads Python as one operating system. For each Python project the key is also built as Windows and as macOS
(`platkeys.sh`). A caller outside the Linux key that one of those keys confirms is counted as "other system", not as wrong.
Callers those keys do not confirm stay wrong, even if a person would accept them. The strict number, without this rule, is
reported too. Rust keys stay single-system.

Pass marks for the new version, all 8 projects pooled
1. found at least 98 % and not lower than old.
2. wrong below 0.5 %.
3. answers that miss a required caller without any warning: at most 1 % of answers, and not more than old.
4. needless warnings on at most 15 % of answers.
5. average answer at most 1.3 times old, warning block at most 8 places plus the total.
Run once. A failed mark is reported as failed.
