# Round 9: does SCMT help an offline model? Fixed before any paid request (2026-12-25)

Models, through OpenRouter: `qwen/qwen4-35b-a3b` and `meta/muse-glimmer-1.5`. SCMT = the installed program. Script: `bench/llm9.py`.
Both models get the same questions, the same instructions and the same limits, in two ways:
- **scmt**: the 7 SCMT tools and `read_file`
- **text**: `grep` (regular expressions, file name filter), `list_files` and `read_file`
Both ways end with the tool `answer`. Limits: 15 steps, 8000 characters a tool result, 4000 output tokens a step, temperature 0.3.
SCMT's `project` argument is removed: a model may only see the project of its question.

## 60 questions, open-source projects only
- 40 "where is the code that does this": from the 50 code questions of round 8, in each project the 3 that avoid the words of the wanted
  name and the first of the 2 that may use them. Right: one of at most 3 places given is an accepted place.
- 20 "who calls this function": 2 from each of 10 projects (Rust: httparse, semver, gif, roxmltree, handlebars. Python: idna, packaging,
  tomlkit, soupsieve, werkzeug), drawn with a fixed seed from functions with 2 to 8 callers in the key of rust-analyzer or pyright. Left out:
  functions with unresolved places, mentions that are not calls, two of one name in a file, dunder names, or a call to themselves.
  Right: exactly the callers of the key, none missing and none too many. Also reported: found and wrong pairs.
A run without an answer counts as wrong.

These questions were used before to compare versions of SCMT, so they are not new to SCMT. They are new to this comparison. The models may
remember these well-known projects; that helps both ways alike.

## Pilot
10 questions fixed by the script (7 of the first kind, 3 of the second), both ways, one repeat, both models, the cheap one first. It decides
only what the full test costs and whether a model can use the tools: at least 80 % of its runs end with `answer`, and at most 10 % of its tool
calls are malformed. It proves nothing about SCMT. Pilot runs count in the full test only if script and questions stay unchanged.

## Marks of the full test, for each model apart
1. right answers: scmt at least 10 percentage points above text.
2. tokens (input and output, all steps): scmt at most 0.7 times text.
3. neither kind of question more than 5 points worse with scmt.
"SCMT helps this model" needs all three. A failed mark is reported as failed. With fewer than 60 questions or 3 repeats the result is called a
first indication, whatever it shows. Runs stopped by the network or by the spending stop are run again or named, never counted as wrong.

## Money
The script needs a spending stop. Before each request it adds the highest price that request can have to all money spent so far, in every
earlier run too, and does not send it if that is above the stop. The key is read from `~/.config/openrouter/key` and never printed or saved.

## Amendment after the first pilot, 2026-12-25
The first pilot (40 runs, $0.14) is void: `grep` skipped the project folder itself and always said "nothing found", so the text way was
blind. Its runs are kept in `results9/void-grep-bug` and count nowhere, except that their money counts towards the stop.
Changed before the second pilot, for both ways: `grep` repaired; a tool result may have 16000 characters instead of 8000, because 200 lines
of `read_file` were often cut, which costs the text way more. The self-test now checks that `grep`, `list_files` and SCMT's `outline` reach
every accepted place of all 60 questions. Questions, answers, instructions and marks are unchanged. The whole pilot is run again.
