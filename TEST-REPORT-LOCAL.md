# SCMT test report: two tiny models on one PC

Can a very small offline model find its way in code, and does SCMT help it? Round 11, 25 December 2026.
Everything ran on this PC. Cost: nothing. Nothing was sent anywhere.

**Result.** No. Neither model is useful for this job, with or without SCMT.

- **Working alone** they got 1 and 2 of 20 questions right with SCMT, and 0 of 20 with text search.
- **With SCMT's finished answer put in front of them** they got 14 and 18 of 58 right (24 % and 31 %). The mark for "useful" was 80 %.
- **A plain program that copies the same SCMT answer, without any model, gets 50 of 58 right (86 %).** Here the model makes the result worse.

## The contestants

| | qwen3:1.7b | qwen2.5-coder:3b |
|---|---|---|
| Size on disk | 1.4 GB | 1.9 GB |
| Parameters | 2.0 billion | 3.1 billion |
| Thinks before answering | yes | no |
| Compression | Q4_K_M | Q4_K_M |

PC: GTX 1650 with 4 GB, Ollama 0.13.5. Both models ran completely on the graphics card, one at a time.

## Part A: working alone

The model gets a question and the tools, and has 15 steps. 20 questions, asked once in each way.

| Exactly right | qwen3 + SCMT | qwen3 + text search | coder + SCMT | coder + text search |
|---|---|---|---|---|
| Small projects | 1 of 10 | 0 of 10 | 2 of 10 | 0 of 10 |
| Large projects | 0 of 10 | 0 of 10 | 0 of 10 | 0 of 10 |
| **Together** | **1 of 20** | **0 of 20** | **2 of 20** | **0 of 20** |
| Tokens a question, small / large | 4,769 / 11,832 | 6,420 / 7,889 | 39,915 / 35,654 | 18,462 / 49,777 |
| Seconds a question, small / large | 23 / 56 | 34 / 62 | 59 / 92 | 31 / 176 |

The rule was: at least 4 of 20 right in one way, or the model does not go on to all 118 questions. Neither did.
One or two right answers out of 20 can be luck, so this part does not show that SCMT helps.

## Part B: the answer handed over

The program looks up the information itself. The model only has to read it and write down the callers. 58 questions, asked once in each way.

| | qwen3 | coder | no model, SCMT's answer copied by a program |
|---|---|---|---|
| **Exactly right with SCMT's answer** | **14 of 58 (24 %)** | **18 of 58 (31 %)** | **50 of 58 (86 %)** |
| Callers found, of 588 | 283 | 317 | 579 |
| Wrong callers named | 261 | 64 | 9 |
| Tokens a question | 1,554 | 663 | none |
| Seconds a question | 18 | 6 | not measured |

14 against 18 is too close to say which model is better at being exactly right. The coder model did name far fewer wrong callers.

**With the raw text search lines instead, both models got 0 of 58 right. That is not a fair comparison.** `grep` prints the line of the call,
but not the name of the function around it. Only 16 of the 588 callers can be seen in those lines at all, and only 5 of the 58 questions could be
answered from them. So this shows that the lines alone are not enough, not how much better the models work with SCMT.

## The marks set before the test

| Mark | qwen3 | coder |
|---|---|---|
| Useful: at least 80 % right | **failed** | **failed** |
| SCMT helps, part B: at least 10 points more right | reached (+24), but see above | reached (+31), but see above |
| SCMT helps, part A (20 questions, a first indication only) | not reached (+5) | just reached (+10), 2 questions against 0 |

The marks for part B were reached on paper only, because text search had almost no chance there. They should not be quoted as a success.

## How they fail

- **They write the answer in the wrong form.** Asked for `file::name`, qwen3 often gives `file:267 name`, copied from SCMT, or just a line number.
  A second score that forgives this was added after seeing the first results: 17 instead of 14 for qwen3, 20 instead of 18 for coder. It changes nothing.
- **They answer with the function itself** instead of the functions that call it.
- **They leave out the file.** Many functions share a name. Asked about one certain `resolve`, qwen3 asks SCMT for any `resolve`, gets a list of
  candidates, and names one of those.
- **They mix up "calls" and "is called by"** and use the wrong one of the two tools.
- **The coder model does not stop.** On the small projects it used all 15 steps on every question with SCMT.

## Next to the large models

The large models of round 10 answered the same kind of question alone, with SCMT: Qwen4 35B got 96 % and Muse Glimmer 100 % exactly right.
The limits were not the same (the tiny models had less room for text), so this is a rough comparison. The distance is still clear: the weak part here
is the model, not the information it gets.

## How far to trust this

- Each question was asked once, and part A has only 20 questions.
- All 58 questions of part B, and half of part A, ask who calls a function. Other work, such as explaining or writing code, was not tested.
- The models had 16,384 tokens of room. The longest prompt was 13,531, so nothing was cut off without notice.
- qwen3 ran into the limit of 2,000 output tokens in 4 of its 58 runs with SCMT and 18 of its 58 with text search. More room might help it a little.
- Text search output was cut at 6,000 characters in 18 of 58 questions. SCMT's answers were never cut.
- The rules were written before the first question, but the commit that records them landed about a minute after the test had started.
- The program without a model was first counted wrongly (25 of 58), because of a mistake in the script that reads SCMT's answer. The repair did not touch
  anything the models saw.
- Two other models were being downloaded during part of the qwen3 run, so its times are approximate.

## What to do with it

- **Do not use these two models to find callers.** Run `scmt callers NAME` and read the answer: it is faster and far more often right.
- **For an offline helper, use a much larger model.** Where between 3 and 35 billion parameters it starts to work is not known yet.

## Ollama version
All results in this report were made with **Ollama 0.13.5**. It was updated to **0.40.26** on 25 December 2026, after the last run. Later tests use the
new version, so they must not be put next to these numbers without a repeat of at least one of these two models on the new version.

Rules: `bench/RULES11.md`. Script: `bench/llm11.py`. Second score: `bench/soft11.py`. Results: `bench/results11/`.
