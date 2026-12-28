# Round 2, frozen before the change was written (2026-12-24)

Question: can a reader trust a `callers` answer?

Projects
- Development: everything from round 1, including its held-out projects (their misses have now been read).
- Held out, chosen by name only, code not opened: Rust ttf-parser, quick-xml, gif, textwrap; Python werkzeug, serial, mako.
  Whether keys can be built is checked first; a project whose key cannot be built is dropped and named in the report.

Measures, old codemap (commit before the change) against new, same keys, same scoring as round 1
- found, wrong: as in RULES.md.
- silent miss: a required caller that is nowhere in the answer (not as caller, mention, check line), while the answer
  does not say that it is incomplete.
- needless warning: answers that say "incomplete" although no required caller is missing / all answers.
- size: tokens (4 characters = 1) of the `callers` text answer, average and largest warning block.

Pass marks for the new version, all held-out pairs pooled
1. found not lower than old; wrong below 0.5 %.
2. silent misses at most a third of old. If old has fewer than 10, report the numbers without a pass or fail.
3. needless warnings on at most 15 % of answers.
4. warning block: at most 8 places plus the total. Average answer at most 1.3 times old.
Run once. If a mark fails, it is reported as failed.
