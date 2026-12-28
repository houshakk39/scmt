# Round 23: Mistral 5 Nano, with SCMT and with text search (2026-12-28)

Committed before the first request of either way.

**Question:** does SCMT beat text search with `mistralai/mistral-5-nano`?

**Set-up:** as round 22 (`RULES22.md`): the same questions, instructions, scoring, 15 steps, 2,000 tokens a step, result cutting, history blanking, frozen SCMT, one run per question and way, the two ways of a
question one after the other, three jobs at a time. Changes: through OpenRouter, only `mistral/zdr` (zero data retention), at most $0.0525 in and $0.15 out per million tokens; thinking on,
**no temperature, top_k or top_p**, which this model does not accept. Script `llm23.py`. The only spending limit is what is left in the account, $0.345.

**How many questions** (the user's decision): first the first 20 questions of the set, both ways. They are all "where is the code", small projects. Then the cost of all 98 is projected as
(cost of these 40 runs) x 12.32, the ratio of all to these in round 22's cost.
- If the projection is at most $0.31 (90% of the balance): all 98 questions.
- If not: 20 questions of each kind. The 20 "where is the code" ones are those already run; 20 "who calls" ones are added: 10 small and 10 large, evenly spaced in the set's order.

**Marks:** with all 98, as in rounds 20 to 22 (SCMT right on at least 10 more; "without reservation" also needs a two-sided sign test below 0.05). With 40 questions there are **no marks**: counts only.

**Reported whatever comes out:** right both ways, per kind and size, callers found, wrong callers, no answer, tokens, steps, replies cut at the token limit, cost.
A failed request is not counted and is run again. No run that gave a result is repeated. If the money runs out, the finished pairs are reported as unfinished.

**To be said with the result:** SCMT's own questions, one model, one run, hosted.

Changed before any run gave a result: the first try still sent top_p 0.95, which the provider refused (HTTP 400, nothing charged; `results23/errors.jsonl`).

Changed after 9 runs: Mistral refuses a history holding an empty reply (HTTP 400), so `(no reply)` is sent in its place. The 9 runs stay; the run that was refused is run again.
