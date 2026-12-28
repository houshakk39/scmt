# Round 22: DeepSeek V4.1 Flash 1214, with SCMT and with text search (2026-12-28)

Committed before the first request of either way.

**Question:** does SCMT still beat text search with `deepseek/deepseek-v4.1-flash-1214`?

**Set-up:** the same 98 questions, instructions, scoring and limits as rounds 20 and 21: 15 steps, 2,000 tokens a step, temperature 0.3, top_k 20, top_p 0.95, tool results cut at 6,000 characters,
old tool results blanked at about 28,000 tokens, thinking on and not fed back, the frozen SCMT of round 20. Through OpenRouter, only the 8-bit providers Morph, Doubleword, Pareto, Tenstorrent,
SiliconFlow and Parasail, at most $0.075 in and $0.30 out per million tokens. Script `llm22.py`. One run per question and way, the two ways of a question one after the other, three jobs at a time.
The only spending limit is what is left in the account, $0.64 (the user's decision).

**Marks**, as in rounds 20 and 21:
1. SCMT right on at least 10 more questions than text search. If text search gets 89 or more, this cannot be reached; it still counts as failed.
2. "Better without reservation" also needs a two-sided sign test below 0.05.

**Reported whatever comes out:** right of 98 both ways, small and large projects, both kinds of question, callers found, wrong callers, no answer, tokens, steps, replies cut at the token limit, cost, providers.
A failed request is not counted and is run again. No run that gave a result is repeated. If the money runs out, the round is reported as unfinished, on the finished pairs, without the marks.

**To be said with the result:** SCMT's own questions, one model, one run, hosted.
