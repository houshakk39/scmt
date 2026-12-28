# Round 22 result (2026-12-28): DeepSeek V4.1 Flash 1214, hosted

**Failed, and in the other direction: text search was right on 10 more questions than SCMT.**

| 98 questions | With SCMT | Text search and file reading |
|---|---|---|
| Right | 74 | 84 |
| Small projects (50) | 43 | 49 |
| Large projects (48) | 31 | 35 |
| "Where is the code" (33) | 29 | 32 |
| "Who calls" (65) | 45 | 52 |
| naga (16) / tokio (9) / matplotlib (11) / sqlalchemy (12) | 10 / 5 / 8 / 8 | 8 / 8 / 10 / 9 |
| Callers found, of 549 | 313 | 374 |
| Wrong callers | 1 | 2 |
| No answer within 15 steps | 21 | 11 |
| Tool calls a question | 14.7 | 11.5 |
| Malformed calls | 0 | 0 |
| Tokens a question | 66,213 | 53,965 |
| Seconds a question, average / median | 18.0 / 13.5 | 16.0 / 10.9 |
| Cost of the 98 | $0.141 | $0.155 |

Only SCMT right: 4. Only text search right: 14. Two-sided sign test 0.031.

**What was seen in the talks:** 22 of SCMT's 24 failures had been given a caller list. The model typically made many more calls after the first list (median 14 over 75 questions that had one), often looking for
test files that are not in the project copy, and ran out of steps. The SCMT tool set has no file listing; the text set does. Whether that explains the loss was **not tested**.
The only tool errors were reads of files that do not exist.

For comparison, a plain program copying SCMT's lists gets 56 of the 65 "who calls" questions (round 20's frozen SCMT, the same one used here).

SCMT's own questions, one model, one run, hosted (Morph for every request). Rules: `../RULES22.md`, committed before both halves. All 196 runs done, none failed or repeated; $0.296 in 1,583 requests.
Runs in `runs.jsonl`, talks in `../logs/results22-talk.tar.zst`.
