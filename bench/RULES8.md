# Round 8: a better search model. Fixed before any code was written or a model was downloaded (2026-12-25)

Old = commit 3ad1b4a (binary `bench/work/bin/new7`, the installed one), called A. All candidates use model files of MinishLab, unchanged:
- A: potion-base-8M (now). B: blink-8M-int8. C: blink-code-16M-int8. D: C for code, B for documents.
Everything else stays the same: 0.5 keywords + 0.5 model, the splitting of names into words, the texts given to the model.
D only: scores of two models cannot be compared, so the best model score is taken for code and for documents apart. Decided now, not tuned.

## Part 1: choose with the old questions (all seen before: they choose, they prove nothing)
Code: the 24 code questions of TEST and the 12 of DEV in `questions.py`. Documents: the 18 of `docq.py`.
- right in the first 3: an accepted place is among the first 3 places of the default answer. **This decides.**
- also reported: right within 500 tokens (2000 characters, the count behind the earlier "33 of 36"); mean of 1/rank; the 28 questions of
  `docdev.py` and the 10 `program02` questions.
Choice: the most right in the first 3, code and documents together, with neither lower than A. Equal: the smallest program.
If no candidate qualifies, round 8 ends here. No tuning of weights to rescue a candidate.

Loader: the new loader with the files of A must answer every question above byte for byte like the old program.
Compatibility: `model2vec-rs` (separate program in `bench/`, not a dependency of SCMT) loads the same files; on lower-case words without
punctuation the cosine between its vector and SCMT's is at least 0.9999, for A, B and C.

Measured for each candidate, release build, candidates in turn so that a busy moment hits all of them:
- program size in bytes
- peak RAM of one `search` command (`/usr/bin/time -v`, highest of 5)
- time of one `search`: 20 runs after one warm-up, median and slowest, on a small project (fancy-regex, `work/test/fancy`) and a large one
  (`work/r7/cpp`), as a command and through a running server
Limits of part 2 (RAM 1.1 times, median time 1.2 times A) are reported now, but do not decide part 1.

## Part 2: only after the owner's second go
Freeze the choice in a commit. New projects, not opened before, named in an amendment here before download: at least 40 code questions
(Rust, Python, C, C++) and 20 document questions, committed before any search is run. Old and new each run once.
1. code questions right in the first 3: not fewer than old.
2. document questions right in the first 3: not fewer than old.
3. at least 3 more right in total, or a program at least 20 % smaller.
4. program not bigger than old.
5. peak RAM at most 1.1 times old.
6. median search time at most 1.2 times old.
7. mean answer length at most 1.1 times old.
8. `callers`, `callees`, `impact`, `path`, `outline`, `show`: byte for byte the same as old.
9. `cargo test --release` passes, and a running server answers like a fresh one after random edits (`again.py`).
A failed mark is reported as failed. Merge and install only when the owner says so.

## Amendment for part 2, 2026-12-25, before any of these projects was downloaded
New = commit 36d9dea (binary `bench/work/bin/new8`): blink-code-16M-int8, and the model is loaded once per process (answers unchanged).
The projects are chosen by name, code not opened. They are well-known, so the writer of the questions may remember parts of them.
- Code, 50 questions, 5 a project. Rust: walkdir 2.5.0, hound 3.5.1, similar 2.6.0. Python: httpx 0.27.2, marshmallow 3.21.3, sqlparse 0.5.1.
  C: cJSON 1.7.18, zlib 1.3.1. C++: fmt 10.2.1, plog 1.1.10.
- Documents, 25 questions, 5 a document, all in one folder: ripgrep 14.1.0 GUIDE and FAQ, just 1.36.0 README, zstd 1.5.6 format description,
  fzf 0.55.0 ADVANCED.
Questions: written by reading the code and documents, without running any search tool, and committed with all accepted answers before the
first search. In each project 3 questions avoid the words of the wanted name, 2 may use them. Every place that truly answers a question is
accepted, not only the best one. After the first search no question or answer changes.
A project that cannot be downloaded is dropped and named, not replaced.
Marks 5 and 6: measured as in part 1, on fancy-regex and `work/r7/cpp`, command and server; each must hold.
Mark 7: mean over all 75 answers. Mark 8: on the development projects and the new ones.
Reported too, decides nothing: 1/rank, right within 500 tokens, results by language.
