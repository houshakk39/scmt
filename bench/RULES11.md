# Round 11: the two tiny models on this PC (2026-12-25)
Written before any test question was asked. Free, nothing leaves the PC. For fun, but scored like the others.

Models, one at a time, through Ollama: `qwen3:1.7b` (with its thinking) and `qwen2.5-coder:3b`, both Q4_K_M, on a GTX 1650.

**Part A, alone.** The 20 pilot questions (10 of round 9 on small projects, 10 of round 10 on large ones), with SCMT and with text search, once.
Same prompt, tools, 15 steps, temperature and scoring as before. If a model gets at least 4 of 20 right in one of the two ways, it does all 118
questions; if not, part A ends there for that model: it cannot do the job alone.

**Part B, handed over.** The 58 caller questions of round 10 with a right key. The program calls the tool itself and gives the result with the question: the answer of
`scmt callers FILE::NAME`, or all lines with the name (`grep -w`). The model only has to read it and call `answer` (at most 3 steps).
For comparison: the callers in SCMT's answer taken over by a program, without any model.

**Different from rounds 9 and 10, for both ways alike:** 16384 tokens of context, tool results cut at 6000 characters, 2000 output tokens a step, the
oldest tool results are blanked when the context is full, and tool calls written as plain text count as calls. `grep` is repaired: a filter with a path
works now. So the numbers cannot be compared exactly with the large models.

The two questions with a wrong key (`common-tokio-4`, `common-sqlalchemy-2`) are left out. Only fault found beforehand, on a demo project that is no
test question. Marks: "useful" means at least 80 % right; "SCMT helps" means at least 10 points more right than text in the same part.
Part A with 20 questions is a first indication only.
