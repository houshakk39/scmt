# Round 20: Qwen3.5-4B working alone, with SCMT and without, 98 questions (DRAFT, not started)
Asked for by the owner. The rules are fixed before the first counted question. This is the main result; round 18 (20 questions) was the first indication.

**Questions:** the 98 of round 11 part A that round 18 did not use: 50 on small projects (33 "where is the code", 17 "who calls") and 48 "who calls" on large ones
(naga 16, sqlalchemy 12, matplotlib 11, tokio 9). Each once with SCMT and once without, 196 runs, the two ways directly after each other. The 20 questions
of round 18 are left out because SCMT was changed after looking at some of them. The two questions with a wrong key stay out.

**The two ways, as in round 18**
- **SCMT:** search, callers, callees, impact, path, outline, show, and read_file; no grep.
- **Without SCMT:** grep, list_files, read_file; no SCMT.

**Frozen:** SCMT at commit 9e47827, one copy of the program (sha256 fda78cc3ee339806…), checked at every start. No change to SCMT, prompt, tools, questions, keys
or scoring until all runs are done. If a fault is found on the way, it is written down and the run goes on.

**Same as round 18:** Qwen3.5-4B Q4_K_M, thinking on (checked first), TurboQuant, 32768 context, 15 steps, temperature 0.3, 2000 tokens a step (thinking included),
tool results cut at 6000 characters, talk up to about 28000 tokens, then the oldest tool results are blanked. Strict scoring: a question is right only if every
place is found and nothing wrong is added. No answer counts as wrong.

**New: the thinking is saved** for every step, in `results20/thinking.jsonl`. It is only written down: the model does not get it back, as before, and it does not count
in the score.

**Marks, as in round 18**
- "Useful": at least 80 %, that is 79 of 98.
- "SCMT helps": at least 10 points more right than without, that is 10 questions more.
- The chance of so uneven a split without a real difference (sign test) is given too. New, stricter than round 18: "better" is only said without reservation if the
  10 points are reached and that chance is below 5 %. Otherwise the result is called open.

**Reported, whatever comes out:** right of 98, and apart for small and large projects and for the two kinds of question; callers found, wrong callers, no answer; seconds a
question (average and median); tool calls, malformed calls, tokens. The small and large parts alone are extra information, not the main result.

**Stops:** a failed request is not counted, is listed, and that run is done again. Five failed requests stop the round; it can go on where it stopped. No run that gave a result
is repeated. If the round ends early, it is reported as unfinished, with only the questions done both ways and without the marks.

**To be said wherever the result is quoted**
- The questions come from SCMT's own test set, written for this project.
- The 98 are new for this model working alone, but not unseen: larger models answered them in rounds 9 and 10, the 48 large ones were used in rounds 11 to 17 with SCMT's
  answer handed over, and SCMT's answers to those 48 were compared before and after the changes of round 19.
- One small model, one PC, one run per question.
- `common-naga-1` failed 4 of 4 working alone (rounds 18 and 19) and is not among the 98.

**Time:** about 8 hours, from the averages of round 18; a few very slow questions can make it longer.
