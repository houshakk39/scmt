# Round 17: Qwen3.5-4B without SCMT (2026-12-26)
Asked for by the owner. Written before any counted question.

- `4b-off-noscmt` and `4b-think-noscmt`: model file, server options, 58 questions, prompt, scoring, sampling and limits of `4b-solo` and `4b-think`, one run each.
  No seed is fixed, as in the runs with SCMT.
- The only difference: in place of SCMT's answer the prompt holds every line of the project with the function's name (`grep -n`, word match), the "text" way of
  round 11, cut at 6,000 characters as there. No SCMT program or data is used, and the model gets no tool but `answer`.
- Thinking is checked before each pass by the separate thinking text in a direct reply: none when off, some when on.
- **Known limit, stated in advance (round 11):** these lines do not name the function around a call. Only 16 of the 588 callers can be seen in them and only 5
  of the 58 questions can be answered from them. So this measures what the model does with raw lines in one pass. It is not a test of a model that may open
  files itself, and must not be quoted as "SCMT against normal repo access".
- Read against the three runs with SCMT; one run here. No mark is set, because the outcome is largely fixed by the limit above.

**Added afterwards:** `4b-think-noscmt` was stopped early on the owner's word. State when that was decided: 10/58 (0/10 right, 33 wrong callers, 2 no answer,
95 s a question). Two more questions finished before the stop, so the file holds 12/58: 0/12 right, 39 wrong callers, 2 no answer, 89 s a question.
