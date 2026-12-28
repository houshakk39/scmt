# Round 12: three more tiny models on this PC (2026-12-25)
Written and committed before any counted question. Free, nothing leaves the PC. Ollama 0.40.26 (round 11: 0.13.5).

Question: can a model that runs on a 4 GB card read SCMT's answer and give it back correctly?

Order, set by the owner, one model at a time:
1. `qwen3.5:2b` (Q8_0, Ollama's standard version), 16384 tokens of context, `presence_penalty` 0 instead of its default 1.5, which works against
   lists that repeat file names; the other models do not use it
2. `qwen3:4b` (Q4_K_M), 16384
3. `granite4.2:3b` (Q4_K_M), 6144: the largest size tried that runs completely on the graphics card (8192: 87 %)
4. `qwen3:1.7b` (Q4_K_M), 16384, the repeat of round 11
5. `granite4.2:3b`, 16384, the same as the others (71 % on the card)

Before the counted questions each model gets one question on the demo firmware. It does not count.

**Step 2, handed over:** the 58 caller questions of round 11, once each, with SCMT's answer. Same prompt, tools, temperature 0.3, 2000 output tokens
a step, at most 3 steps, strict scoring. No text search: its lines name only 16 of the 588 callers, so it was no fair comparison.
The forgiving score of round 11 (`soft11.py`) is shown next to it and decides nothing.

**Step 3, alone:** only for a model with at least 29 of 58 right in step 2: the 20 pilot questions of round 11, with SCMT and with text search.

Marks:
- Useful: at least 80 % right in step 2 (47 of 58).
- Better than no model: more than 50 of 58, which a program copying SCMT's answer gets.
- Comparable with round 11: `qwen3:1.7b` gets 9 to 19 of 58 again (14 before).

Change of order on 2026-12-25, after the first few questions of `qwen3.5:2b`, by the owner: `qwen3:4b` runs last, because its practice question took
8 minutes. The run was stopped for this and continues where it was; finished questions are kept. Nothing else changes.

Stopped early on 2026-12-25, by the owner: `granite4.2:3b` at 16384 after 7 of 58 questions (4 right, 3 without an answer), after seeing those
results. It took about 6 minutes a question and hit the output limit as it did at 6144. The 7 finished questions are kept and reported as a partial
result; no mark is given for it. `qwen3:4b` follows directly.

Stopped early on 2026-12-25, by the owner: `qwen3:4b` after 8 of 58 questions (7 right, 1 without an answer), after seeing those results, to make
room for a speed test of `qwen3.5:2b` in another program. Partial result, no mark.
