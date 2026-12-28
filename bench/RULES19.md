# Round 19: five questions again after two changes to SCMT (2026-12-26)
Asked for by the owner. Written before the runs. A check of the changes, not a result: the five were picked because of what happened in round 18.

- Changes: `callers` with a name of several functions gives their exact names and caller counts instead of all lists mixed; uncertain places are marked
  "UNVERIFIED: not confirmed as callers, don't list them unless you check the code".
- Questions: `common-naga-1`, `common-matplotlib-1`, `many-tokio-1` (missed in round 18), `many-naga-1`, `many-matplotlib-1` (right in round 18).
- Model, server, limits and scoring as in round 18, SCMT way only, one run each. The SCMT that is tested is `target/release/scmt`, not the installed one.
- A question is run again only if it fails or looks flaky; every run is kept and reported.
- The changes were made with these questions known, so they may not count as new evidence. The full run has the 98 questions of round 11 that were
  not used in round 18 as its main result.

Added after runs 0 and 1 of `common-naga-1` (no answer, wrong) and before run 2, agreed with the owner: SCMT now leaves out uncertain places in modules that cannot
see a private Rust function. Run 2 uses that build, once. The rule was made because of this question, so run 2 is a check of it and nothing more.
