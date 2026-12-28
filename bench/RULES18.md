# Round 18: Qwen3.5-4B working alone, with SCMT and without (2026-12-26)
Asked for by the owner. Written before any counted question. This is the fair tool comparison; round 17 (raw grep lines, one pass) is an internal log only.

- Model and server as `4b-think`: Qwen3.5-4B Q4_K_M, thinking on, TurboQuant, 32768 context. Thinking is checked first by the thinking text of a direct reply.
- The 20 pilot questions of round 11 part A: 10 on small projects (7 "where is the code", 3 "who calls"), 10 "who calls" on large ones. Each once per way, 40 runs,
  the two ways directly after each other on every question.
- **SCMT:** search, callers, callees, impact, path, outline, show, and read_file; no grep. **Without SCMT:** grep, list_files, read_file; no SCMT.
- The same for both: prompt, 15 steps, temperature 0.3, 2000 tokens a step (thinking included), tool results cut at 6000 characters, strict scoring. The talk may
  fill about 28000 tokens, then the oldest tool results are blanked. Earlier thinking is not sent back to the model.
- Reported: right of 20, wrong callers, callers found, no answer, seconds a question, tool calls a question (`answer` not counted), malformed calls.
- As in round 11: "useful" is at least 16 of 20; "SCMT helps" is at least 10 points more right. 20 questions run once are a first indication only, so the chance
  of so uneven a split without a real difference is given too (sign test). A run without an answer counts as wrong. Failed requests are not counted and are listed.
- The questions come from SCMT's own test set, written for this project; that is to be said wherever the result is quoted.
