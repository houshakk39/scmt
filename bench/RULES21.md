# Round 21: Qwen4-35B-A3B, the text search half (2026-12-28)

Committed before the first text search request. **The SCMT half is already done and its result was known when these marks were set**: 93 of 98, run on 2026-12-28
without rules committed beforehand (`results21/runs-scmt.jsonl`). This round is therefore weaker than round 20, where nothing was known.

**Question:** does SCMT still beat text search when the model is a larger one?

**Set-up:** the same 98 questions, instructions, scoring and limits as round 20: 15 steps, 2,000 tokens a step, temperature 0.3, top_k 20, top_p 0.95, tool results cut at 6,000 characters,
old tool results blanked at about 28,000 tokens, thinking on and not fed back. Model `qwen/qwen4-35b-a3b` through OpenRouter, the same list of fp8 providers as the SCMT half.
Text way: grep, list_files, read_file (the `grep` as repaired after round 10). Script `llm21.py`. One run per question, three questions at a time. Spending limit $0.50.

**Marks**, as in round 20:
1. SCMT right on at least 10 more questions than text search (text search at 83 or less).
2. "Better without reservation" also needs a two-sided sign test below 0.05.

**Reported whatever comes out:** right of 98, small and large projects, both kinds of question, callers found, wrong callers, no answer, tokens, steps, cost, providers.
A failed request is not counted and is run again. No run that gave a result is repeated. If the limit stops the round, it is reported as unfinished, without the marks.

**To be said with the result:** SCMT's own questions, one model, one run, hosted, the SCMT half ran first and without committed rules.
