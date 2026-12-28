# Round 23 result (2026-12-28): Mistral 5 Nano, hosted, 40 questions

**A tie: 35 of 40 right with SCMT, 35 with text search. No marks: fewer than 98 questions (`../RULES23.md`).**

| 40 questions | With SCMT | Text search and file reading |
|---|---|---|
| Right | 35 | 35 |
| "Where is the code" (20, all small projects) | 19 | 18 |
| "Who calls", small (10) | 9 | 10 |
| "Who calls", large (10) | 7 | 7 |
| Callers found, of 128 | 90 | 90 |
| Wrong callers | 0 | 1 |
| No answer within 15 steps | 5 | 2 |
| Tool calls ending at the token limit | 4 | 3 |
| Steps a question | 7.7 | 6.2 |
| Tokens a question | 56,237 | 37,494 |
| Seconds a question | 14.8 | 10.7 |
| Cost of the 40 | $0.085 | $0.055 |

Only SCMT right: 3. Only text search right: 3.

The first 20 questions cost $0.031 for both ways, which projected to $0.38 for all 98, over the $0.31 limit set in the rules, so 20 "who calls" questions were added instead. $0.141 spent in 569 requests.
One malformed tool call (text search). The provider refused two things before and during the first 20 (top_p; an empty reply in the history); both fixes are recorded in the rules.
SCMT's own questions, one model, one run, hosted through `mistral/zdr`. Runs in `runs.jsonl`, talks in `../logs/results23-talk.tar.zst`.
