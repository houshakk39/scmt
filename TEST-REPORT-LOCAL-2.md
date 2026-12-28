# SCMT test report 2: small models on a 4 GB graphics card

Can a small offline model use SCMT? First with SCMT's answer handed to it (rounds 12 to 16), then working alone with tools (rounds 18 to 20). 25 and 26 December 2026.
Everything ran on this PC. Cost: nothing. Nothing was sent anywhere.

**Result, answer handed over.** One can. **Qwen3.5-4B, thinking on, got 149 of 174 right (86 %)**: 50, 50 and 49 of 58 in three runs.

- It is the first small model here to reach the mark for "useful" (47 of 58), in all three runs. The best 2B setup got 43.
- It is **level with, not better than, a plain program that copies SCMT's answer without any model** (50 of 58). For the bare list of callers, `scmt callers`
  is still faster and free of made-up names. The model is worth it where more than that list is needed.
- It needs 28.5 s a question and 3.4 of the card's 4 GB.

**Result, working alone (round 20, the main result).** The same model looked things up itself on 98 questions: **81 right with SCMT's tools, 59 with text search
and file reading.** All marks set beforehand are reached with SCMT: "useful" (79), "SCMT helps" (10 more right; it was 22) and a chance of such a split below 5 %
(it was 0.02 %). Text search missed "useful".

- **The whole gain is on large projects**: 37 against 15 of 48. On small ones it is a tie, 44 of 50 each.
- The questions come from SCMT's own test set. One small model, one PC, one run per question. Details under round 20.

## The task, answer handed over (rounds 12 to 16)

The program looks up SCMT's answer and puts it in front of the model. The model has to list every caller as `file::name`. A question counts as right only if
nothing is missing and nothing is added. 58 questions, 588 callers; the last 20 questions have 16 callers on average, the first 38 have 7.

PC: GTX 1650 with 4 GB, 18 GB of memory. "New server" is `llama-server` from `TheTom/llama-cpp-turboquant` (branch `feature/turboquant-kv-cache`, 205f7cf).

## Final table: three runs each

| Setup | Right, run 1 / 2 / 3 | Right | Time a question | Speed* | Written a question | Callers found | Wrong callers | Card memory | Largest context that fit |
|---|---|---|---|---|---|---|---|---|---|
| **4B, thinking on** | **50 / 50 / 49** | **86 %** | 28.5 s | 30 | 805 | **98 %** | **37** | 3.4 GB | 32K |
| 2B, TurboQuant ("Run A") | 43 / 39 / 43 | 72 % | 14.8 s | 63 | 827 | 88 % | 143 | **1.6 GB** | **256K** (largest tried) |
| 2B, no TurboQuant | 42 / 40 / 43 | 72 % | 16.0 s | **64** | 928 | 87 % | 198 | 1.8 GB | 128K |
| 4B, thinking off | 42 / 40 / 40 | 70 % | **9.4 s** | 23 | **183** | **98 %** | 53 | 3.4 GB | 32K |
| 2B + 0.8B drafter ("Run B") | 38 / 40 / 35 | 65 % | 20.0 s | 47 | 862 | 78 % | 424 | 2.7 GB | 64K |
| Ollama `qwen3.5:2b` | 31 / 39 / 41 | 64 % | 35.4 s | 27 | 916 | 76 % | 459 | 2.9 GB | none tried (4K is the smallest) |
| 2B, thinking off | 31 / 26 / 25 | 47 % | 11.7 s | 59 | 603 | 74 % | 292 | 1.7 GB | as Run A |
| 4B + 0.8B drafter, thinking off | not finished: 21 of 28 | – | 6.0 s | 21 | 97 | – | – | 3.7 GB | 8K |

*Tokens a second, with the time to read the question included. While only writing, the 4B does about 33 and the 2B about 68.
All 4B rows and "2B, thinking off" use TurboQuant. Drafts used: 88 % with the 2B, 93 % with the 4B.

## What is settled

A difference in right answers counts if its 95 % range leaves out 0.

- **4B with thinking is more accurate than every other setup that finished.** +14 points over the best 2B setups (range 7 to 21), +16 over the 4B without thinking
  (6 to 25), +22 over Ollama (15 to 29).
- **Thinking matters.** Without it the 2B loses 25 points and the 4B 16.
- **The new server is much faster than Ollama**: 14.8 against 35.4 s for the 2B. Ollama never put the model completely on the card: 11 % ran on the processor
  at 4K of context, 25 % at 32K. It also used a larger model file (Q8_0 against Q4_K_M), so this compares complete setups, not only the programs.
- **TurboQuant gives room, not speed.** With the 2B the cache shrinks from 384 to 140 MB at 32K and twice the context fits. Accuracy is level.
- **The drafter is not worth it on this card.** With the 2B it takes 35 % longer. With the 4B it was no faster (6.0 against 5.7 s on the same 28 questions) and the
  server stopped at question 29.

**Not shown:** that the new server is more accurate than Ollama (+8 points, range -1 to +17), or that solo is more accurate than the drafter (+7, -1 to +16).

## Which one to use

| For | Setup |
|---|---|
| Best answers | 4B, thinking on |
| Quick answers, some checking | 4B, thinking off |
| Long texts, or other programs on the card | 2B with TurboQuant |

```bash
~/llm-ab/src/build/bin/llama-server -m ~/llm-ab/models/Qwen3.5-4B-Q4_K_M.gguf -ngl 99 -c 32768 -ctk q8_0 -ctv turbo3 --host 127.0.0.1 --port 8080
```

Add `--reasoning off` for the quick version. Thinking is **on** in this server unless it is switched off.

## Round 12: the other small models, on Ollama

| Model | Right | Time a question | Note |
|---|---|---|---|
| `qwen3.5:2b` | 41 of 58 | 36 s | the best of this round; three later runs gave 31, 39 and 41 |
| `granite4.2:3b`, 6K of context | 24 of 58 | 107 s | no answer to 33 questions, 1 wrong caller |
| `qwen3:1.7b`, repeated | 13 of 58 | 36 s | 14 on the older Ollama of round 11, so the two rounds can be compared |
| `granite4.2:3b`, 16K of context | 4 of 7 | 330 s | stopped early |
| `qwen3:4b` | 7 of 8 | 528 s | stopped early, too slow |

None reached the mark for "useful". The speeds were partly measured while other programs were running.

## Round 20: working alone, 98 questions, the main result

Rules approved and committed before the first run (`bench/RULES20.md`), SCMT frozen, nothing changed on the way. Same model, tools, limits and scoring as round 18.
98 questions that round 18 did not use, each once per way: 196 runs, 6.6 hours, no failed request.

| | With SCMT | Text search and file reading |
|---|---|---|
| **Right** | **81 of 98 (83 %)** | **59 of 98 (60 %)** |
| Small projects | 44 of 50 | 44 of 50 |
| Large projects | **37 of 48** | 15 of 48 |
| "Where is the code" (small projects only) | 28 of 33 | 28 of 33 |
| "Who calls" | **53 of 65** | 31 of 65 |
| Callers found | **512 of 549** | 223 of 549 |
| Wrong callers | **7** | 35 |
| No answer | **4** | 22 |
| Time a question, average / median | **72 s / 42 s** | 171 s / 95 s |
| Tool calls a question | **3.6** | 11.5 |
| Tokens a question (read + written) | **12,837** | 43,928 |
| Malformed tool calls | 0 | 5 |

| Large project | With SCMT | Text search and file reading |
|---|---|---|
| naga | 15 of 16 | 2 of 16 |
| matplotlib | 8 of 11 | 5 of 11 |
| sqlalchemy | 9 of 12 | 5 of 12 |
| tokio | 5 of 9 | 3 of 9 |

- **Only SCMT right: 28 questions. Only text search right: 6.** Chance of such a split without a real difference: 0.02 % (sign test).
- **naga gives 13 of the 22 questions of difference.** Without naga SCMT is still ahead, 66 to 57 of 82, but by 9 questions.
- **On small projects SCMT did not make the model more accurate**, only faster (40 against 77 s on average).
- Text search mostly failed by using up its 15 steps: 21 of its 33 misses on large projects had no answer.
- SCMT was faster on 79 of the 98 questions.

**SCMT's 12 "who calls" misses** (corrected on 2026-12-26; an earlier version said SCMT's own list was not fully right in 8 of them):
- In 2 (`common-tokio-5`, `many-tokio-4`) SCMT really had a gap: one caller, `JoinHandle::is_finished`, was only listed as UNVERIFIED.
  In the first the model found it all the same and failed by adding another, wrong one.
- In 6 the list was right, but SCMT names a function inside another one in full (`Axes.errorbar._upcast_err`), and the question asks for the outer one (`errorbar`). A plain
  copy fails on all 6; the model did not always fail for this reason alone.
- In 4 (`common-sqlalchemy-3`, `common-tokio-7`, `many-tokio-3`, `many-naga-8`) the list was right and the model spoiled it or gave no answer.

**Fixed after the run:** Rust code inside blocks such as `cfg_rt! { ... }` is now read, and a call counts for every `#[cfg]` version of a function (before, all but the last
version said "0 callers" without a warning). With outer names filled in by a program, SCMT's lists are right on 65 of the 65 questions, 63 before. These questions showed the fault,
so 65 of 65 is no fresh test, and the score of round 20 stays as it is.

**A plain program that copies SCMT's list, without any model, gets 56 of the 65 "who calls" questions**, the model 53. (Checked after the run, not part of the rules.)
So SCMT makes this model far better at the task than text search does, but for the bare list of callers `scmt callers` alone is still as good and much faster.

**Limits:** the questions come from SCMT's own test set, written for this project. They are new for this model working alone, but not new to SCMT. The 50 small ones had
never been put to a model, but SCMT itself was measured on them or on the same projects in rounds 2 to 8. The 48 large ones were answered by larger models in round 10 and used in rounds 11 to 17 with SCMT's
answer handed over; SCMT's answers to them were compared before and after the changes of round 19. (Corrected: this said that larger models had answered all 98.) One small model, one PC,
one run per question. All 48 questions on large projects are "who calls". `common-naga-1` failed 4 of 4 working alone (rounds 18 and 19) and is not among the 98.

## Round 18: working alone, with SCMT and without

Qwen3.5-4B, thinking on, same server. The model gets a question and tools and has 15 steps. **With SCMT:** SCMT's 7 tools and file reading, no `grep`.
**Without:** `grep`, file list and file reading, no SCMT. Everything else is the same. 10 questions on small projects (7 "where is the code", 3 "who calls") and
10 "who calls" on large ones, each once per way.

| | With SCMT | Text search and file reading |
|---|---|---|
| **Right** | **17 of 20** | **12 of 20** |
| Small projects | 10 of 10 | 9 of 10 |
| Large projects | **7 of 10** | 3 of 10 |
| Callers found | **97 of 97** | 59 of 97 |
| Wrong callers | 29 (27 from one question) | **5** |
| No answer | **0** | 3 |
| Time a question, average | **129 s** | 180 s |
| Time a question, median | 70 s | **61 s** |
| Tool calls a question | **4.0** | 11.8 |
| Tokens a question (read + written) | **16,852** | 34,540 |
| Malformed tool calls | 0 | 0 |

- **Only SCMT right: 7 questions. Only text search right: 2.** Chance of such a split without a real difference: 18 % (sign test).
- **On small projects both ways are about equal.** The gap comes from the large ones.
- **They fail differently.** With SCMT the model found every caller, but named extra ones in 3 questions. With text search it missed callers or used up its 15 steps.
- **SCMT is not clearly faster.** Its lower average comes from one question where text search took 24 minutes; without that question it is 130 against 114 s.
- **About half the tokens and a third of the tool calls** with SCMT.

Two of SCMT's three misses were looked into; its list was correct in both, and the model misused it:

- `common-naga-1`: SCMT warned that one more place *may* be a call. The model could not settle it, took 10 minutes and named it.
- `common-matplotlib-1`: the model asked for the name without the file. SCMT listed five functions of that name, kept apart, and the model copied the callers of all five.

Clearer warnings and a clearer answer when several functions share a name could help small models. Nothing was changed for this test.

## Round 17: internal log only, NOT a fair tool comparison

Raw single-pass `grep` lines in place of SCMT's answer, same model, same 58 questions. The lines do not name the function around a call: only 5 of the 58
questions can be answered from them, so a score near 0 was known beforehand. **This is not "SCMT against normal search"; that is round 18.**

| 4B, answer handed over | SCMT's answer (3 runs) | Raw `grep` lines (1 run) |
|---|---|---|
| Thinking off | 122 of 174 (70 %), hard 39 of 60, 53 wrong callers, 9.4 s | 0 of 58, hard 0 of 20, 276 wrong callers, 11.8 s |
| Thinking on | 149 of 174 (86 %), hard 44 of 60, 37 wrong callers, 28.5 s | stopped early: 0 of 12, 39 wrong callers, 2 no answer, 89 s |
| No model, program copies SCMT's answer | 50 of 58 (86 %), hard 13 of 20, 9 wrong callers | – |

The stop was decided at 10 of 58 (0 right, 33 wrong callers, 2 no answer, 95 s); two more questions finished before it. The hard questions were not reached.

## How far to trust this

- **Round 20 is one run** of one model, on questions from SCMT's own test set, written for this project. Round 18 was only 20 questions.
- **Mostly one kind of question**: who calls a function. Explaining and writing code were not tested.
- **Rounds 13 to 16: the same 58 questions three times.** The runs show how much chance is in a score, not how the models do on other code.
- **One run can mislead.** Ollama moved between 31 and 41. The first single runs also made the 4B without thinking look like the winner.
- Some settings were added during the night, after seeing earlier results: the repeats, the 2B without thinking and the 4B with thinking. The rules of each
  were committed before its first counted question.
- The largest contexts were only started and asked one short question. Quality with a full context is unknown.
- Why the 4B with drafter stopped is not proven. Memory is the likely reason; its log was overwritten by a later check.
- The first start of the 4B with thinking was stopped by a wrong check of mine, before any counted question. See `RULES16.md`.

Rules: `bench/RULES12.md` to `RULES20.md`. Scripts: `bench/llm12.py` to `llm20.py`. Results: `bench/results12/` to `results20/`. Tables: `python3 bench/llm16.py report`, and the same for `llm17.py`, `llm18.py` and `llm20.py`.

## Round 19: three changes to SCMT, checked on five known questions
A check of the changes, not a result: the five questions were picked because of round 18, and the last change was made because of one of them. SCMT way only.

**Changes:** (1) `callers` with a name of several functions lists their exact names and caller counts instead of all callers mixed; (2) uncertain places are
marked "UNVERIFIED: not confirmed as callers, don't list them unless you check the code"; (3) a private Rust function gets no uncertain places in modules that
cannot see it.

| Question | Round 18 | Round 19 |
|---|---|---|
| `common-matplotlib-1` | wrong, 27 wrong callers, 137 s | right, 30 s |
| `many-tokio-1` | wrong, 1 wrong caller, 130 s | right, 100 s |
| `many-naga-1` | right, 104 s | right, 76 s |
| `many-matplotlib-1` | right, 164 s | right, 104 s |
| `common-naga-1` | wrong, 1 wrong caller, 601 s | failed 3 of 3: no answer (300 s); 1 wrong caller (276 s); with change 3, 1 of 2 callers found (153 s) |

- Change 1 worked both times the model met it (`rt`, `resolve_type`). In `common-matplotlib-1` the model asked for the exact name at once, so that one is no proof.
- Change 2 did not help on `common-naga-1`: the model checked the code and took the place for a real call.
- After change 3 SCMT's answer to `common-naga-1` was exactly right; the model left out one of the two callers it was given.
- Without a model, 58 caller questions: 50 right, 579 callers found, 9 wrong, before and after. Change 3 removed 1 of 32 uncertain places; the two real callers
  among them are still listed. SCMT's own tests: 31 pass.
