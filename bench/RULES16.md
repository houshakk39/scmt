# Round 16: Qwen3.5-4B alone with thinking on (2026-12-26)
Asked for by the owner after 34 questions of `2b-off` (thinking off: 19 right; the 2B with thinking on had 27 on the same ones). Written before any counted
question of the 4B, in any setup. It starts by itself when round 15 is done.

- `4b-think`: as `4b-solo` of round 14 (K q8_0, V turbo3, context 32768, or 16384 if that does not fit), but without `--reasoning off`, so exactly the
  options of `solo` in round 13 with the 4B file. The server log must say `thinking = 1`, otherwise the round stops.
- Three runs of the same 58 questions, because every other setup gets three too.
- Read by the rules of round 15: accuracy differs only if the 95 % range of the difference leaves out 0, time from 10 %. 4B is the better daily driver if
  one of its setups is more accurate by that rule than the best 2B setup and takes at most 60 s a question, or if it is not worse and faster.

Changed before any counted question: the first start stopped itself because the server log had no `thinking = 1`. The server prints that line only in
detailed mode (`-v`). Thinking was on: 221 and 215 tokens on the uncounted question against 66 with it off, and a direct request returns a separate
thinking text only without `--reasoning off`. The script now stops if the uncounted question takes fewer than 100 tokens.
