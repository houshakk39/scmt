# Round 13: Qwen3.5-2B with a TurboQuant cache against Ollama (2026-12-25)
Written before any counted question. Free, runs on this PC (GTX 1650, 4 GB, 18 GB RAM). Asked for by the owner.

Question: does `Qwen3.5-2B` in `llama-cpp-turboquant` (branch `feature/turboquant-kv-cache`, commit 205f7cf) beat Ollama's `qwen3.5:2b` in speed, right
answers and room for context?

| Setup | Program | Model file | Cache | Context |
|---|---|---|---|---|
| ollama | Ollama 0.40.26 | Q8_0 | Ollama's default | 16384 |
| plain | llama-server | Q4_K_M (unsloth) | f16 | as solo |
| solo (Run A) | llama-server | Q4_K_M | K q8_0, V turbo3 | 32768, or 16384 if that does not fit on the card |
| spec (Run B) | llama-server | Q4_K_M + Qwen3.5-0.8B Q4_K_M as drafter, `--spec-type draft-simple` | K q8_0, V turbo3 | as solo |

- The 58 questions of rounds 11 and 12 with SCMT's answer handed over, once each; prompt, at most 3 steps, 2000 tokens a step and strict scoring unchanged.
- Sampling the same everywhere: temperature 0.3, top_k 20, top_p 0.95, no presence penalty. One server slot (`-np 1`).
- `ollama` is run again because round 12 measured it while other programs were busy. Its old score, 41 of 58, is shown next to the new one.
- `plain` against `solo` shows what TurboQuant does. `ollama` against `plain` shows program and model file together, not TurboQuant.
- First an uncounted question twice for each setup: card memory and speed. All setups that take at most 60 s for it run the full 58; otherwise only
  the faster of solo and spec, with plain and ollama.
- No other heavy job on the PC; the load is written down before each setup.

Reading the result, fixed now:
- One question more or less is chance. A difference in right answers counts from 6 of 58 (about 10 points); below that it is "no clear difference".
- Faster means at least 10 % less mean time a question.
- Solo or spec wins by mean time a question, unless the faster one is at least 6 questions worse.

Fixed after the quick check, before the counted questions: context 32768 for plain, solo and spec (all layers on the card in all three), 16384 for
ollama as in round 12. All four took less than 60 s, so all four run the full 58, in the order ollama, plain, solo, spec. The server log confirms K q8_0
and V turbo3 (cache 139.5 MiB instead of 384 MiB). In spec the drafter's own cache stays f16, because `-ctk`/`-ctv` do not apply to it.
