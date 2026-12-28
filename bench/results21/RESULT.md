# Round 21 result (2026-12-28): Qwen4-35B-A3B, hosted

**Mark 1 failed:** SCMT was right on 9 more questions than text search; 10 were needed. So the second mark does not count either, although the sign test gave 0.0225.

| 98 questions | With SCMT | Text search and file reading |
|---|---|---|
| Right | 93 | 84 |
| Small projects (50) | 49 | 46 |
| Large projects (48) | 44 | 38 |
| "Where is the code" (33) | 32 | 29 |
| "Who calls" (65) | 61 | 55 |
| naga (16) / tokio (9) / matplotlib (11) / sqlalchemy (12) | 16 / 8 / 9 / 11 | 10 / 8 / 10 / 10 |
| Callers found, of 549 | 546 | 482 |
| Wrong callers | 3 | 22 |
| No answer | 0 | 3 |
| Malformed calls | 5 | 29 |
| Seconds a question, average / median | 10.0 / 8.4 | 12.6 / 7.8 |
| Tokens a question | 18,458 | 33,898 |
| Cost of the 98 | $0.046 | $0.082 |

Only SCMT right: 11. Only text search right: 2. On the large projects the whole difference of 6 comes from naga.

SCMT's own questions, one model, one run, hosted. The SCMT half ran first and without committed rules (`RULES21.md`).
The runs are in `runs.jsonl` (text) and `runs-scmt.jsonl`, the talks in `../logs/results21-talk.tar.zst`.
