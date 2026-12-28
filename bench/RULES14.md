# Round 14: Qwen3.5-4B, alone and with the 0.8B drafter (2026-12-25)
Written before any counted question, while round 13 was running. Asked for by the owner. It starts by itself when round 13 is complete.

- `4b-solo`: Qwen3.5-4B Q4_K_M (unsloth), K q8_0, V turbo3, context 32768, or 16384 if that does not fit on the card.
- `4b-spec`: the same with the 0.8B Q4_K_M drafter (`--spec-type draft-simple`), context 16384, or 8192 if that does not fit.
- `2b-off`: Qwen3.5-2B Q4_K_M as `solo` of round 13, but thinking off. Added because thinking was meant to be off by default in llama-server; its
  log says `thinking = 1`, so round 13 ran with thinking, as did Ollama. Round 14 uses `--reasoning off` in all three, and 4B is compared with `2b-off`
  first. Against round 13 two things differ, the model and thinking.
- "Fits" means: the server starts with every layer on the card and answers the uncounted question twice. A setup that does not fit is not run.
- The 58 questions, prompt, scoring and sampling of round 13. No other heavy job.
- Reading the result as in round 13: right answers differ from 6 of 58 on, time from 10 % on. 4B is the better daily driver if it has at least 6 more
  right than the best 2B setup and takes at most 60 s a question, or if it is not worse and faster.

What happened: the server of `4b-spec` (context 8192, 3694 of 4096 MiB) stopped answering at question 29, the first with 10 or more callers; the other 30
questions are not counted. The reason is not proven: its log was overwritten by the context check afterwards. At 16384 the log does show "out of memory".
The setup is reported as not finished and gets no repeats (rule of round 15). Largest context that started: 32768 for `4b-solo` (65536: out of memory),
8192 for `4b-spec`.
