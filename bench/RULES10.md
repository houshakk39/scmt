# Round 10: the harder test with offline models. Fixed before any paid request (2026-12-25)

Why: in the pilot of round 9 both models got 10 of 10 with and without SCMT. Those projects are small, so text search is enough there.
This round asks the same thing where text search should have a harder time. That choice favours SCMT and is said so in every report: the
result holds for large projects and these kinds of question, not for code questions in general. Round 9's pilot stays in the report.

Models, two ways (**scmt**, **text**), tools, instructions, limits and scoring: as in RULES9.md with its amendment. Script: `bench/llm10.py`,
which runs the unchanged engine of `llm9.py`. SCMT = the installed program; it is not changed for this round.

## Projects, all open source, copied from this PC by `prepare10.py`
Rust: tokio 1.55.0, naga 30.0.2. Python: matplotlib, sqlalchemy. Each has 100,000 to 230,000 lines. Taken out of the copies: tokio's Windows files,
loom tests and `src/doc`, naga's GLSL reader and optional dependencies that are not on this PC, because the key cannot be built for them.

## 60 questions "which functions call this one directly", none of "where is the code"
- 30 **common**: at least 4 functions in the project have this name, and the asked one has 2 to 20 callers.
- 30 **many**: fewer than 4 functions have this name, and the asked one has 10 to 40 callers.
The question gives name, file and line. Drawn by `llm10.py draw` with seed 10, in turn from each project, each name once.
Keys: rust-analyzer and pyright (`keys10.sh`). Left out, by `pick10.py`, which never looks at SCMT or a model: functions with unresolved
places, mentions that are not calls, two of one name in a file, dunder names, calls to themselves, functions of a trait or a trait
implementation, and methods whose name also stands in a base or derived class, because a call there has no single right target.
Right: exactly the callers of the key, none missing and none too many. Also reported: callers found, and wrong callers.
The drawn questions are kept in `questions10.json` and are not changed afterwards. If a key turns out wrong, that is reported, and the
question is dropped for both ways and both models.

First draw thrown away before any model or SCMT saw a question: a check of the keys against the source found `generate_driver_url` with three
callers that only redefine the name. Python functions with a caller of their own name are now left out too.
Second draw thrown away too, again before any model or SCMT saw it: matplotlib's 84 type stub files (`.pyi`) made its key miss calls from other
files (`pchanged`). The stubs were removed from the copy, the key was built again, and the 60 were drawn a third time.

## Pilot
10 questions: the first 5 drawn of each kind, both ways, one repeat, both models, the cheap one first. It decides only what the full test
costs. It counts in the full test only if script and questions stay unchanged.

## Marks of the full test (60 questions, 3 repeats), for each model apart
1. exactly right answers: scmt at least 10 percentage points above text.
2. tokens (input and output, all steps): scmt at most 0.7 times text.
3. neither kind of question more than 5 points worse with scmt.
"SCMT helps this model on large projects" needs all three. A failed mark is reported as failed. Anything less than the full test is a first
indication. A run without an answer counts as wrong. Runs stopped by the network or the spending stop are run again or named.

## Money
As in round 9, with its own ledger `results10/money.jsonl` and its own stop. No paid request before the owner approves the cost.
