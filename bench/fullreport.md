# SCMT: the full report

All 23 test rounds, 24 to 28 December 2026: what was tested, how, what came out, what it cost, every failure by name, and what was thrown away and why.

SCMT is a command line tool and MCP server that reads source code (Rust, Python, C, C++, Markdown) and answers "who calls this function" and "where is the code
that does this", offline and without an index.

Every total of rounds 9 to 23 is counted by a script ([`bench/fullreport.py`](bench/fullreport.py)) from the saved answers of all {{runs}} model runs. The script scores every saved
answer again, compares it with the saved verdict, and compares the totals with the ones published earlier. It stops at the first difference; {{checks}} comparisons passed.
For rounds 1 to 8 it checks the main totals against the saved score files; other details of those rounds are quoted from [`REPORT.md`](REPORT.md).

## 1. The short version

**Main result (round 20).** A small offline model (Qwen3.5-4B on a 4 GB graphics card) answered 98 questions about code twice, once with SCMT's tools and once with
text search and file reading. Rules, questions and pass marks were committed before the first question.

{{r20sum}}

28 questions were right only with SCMT, 6 only with text search. If both ways were equally good, a split this uneven would come up by chance in {{r20p}} of cases.

**With a larger model the gain was smaller (round 21).** A hosted 35B model got 93 of the same 98 questions right with SCMT and 84 with text search. That is 9 apart; the mark set before the text search half was 10, so **it was not reached** (section 8).

**With DeepSeek V4.1 Flash, SCMT did worse (round 22).** 74 right with SCMT, 84 with text search, on the same 98 questions, rules committed before both halves. **SCMT has not been shown to help models in general** (section 9).

**With Mistral 5 Nano it was a tie (round 23): 35 of 40 both ways.** Only 40 questions, not the 98, so it has no pass mark and cannot be compared directly with the other rounds (section 10).

**What this does not say:** the questions are from SCMT's own test set, round 20 is one small model with one run per question, and there on small projects there was no gain in right answers.

### What you can say, and what you cannot

| Safe to say, with its source | Do not say |
|---|---|
| "With SCMT a 4B model on a 4 GB card got 81 of 98 code questions right, with text search 59. The questions are from our own test set." (round 20) | "SCMT makes models 37 % better." It is one model and one question set |
| "The gain was on large projects: 37 against 15 of 48. On small projects it was a tie, 44 of 50 each." (round 20) | "SCMT helps everywhere" |
| "It used 12,837 tokens a question instead of 43,928, and 72 seconds instead of 171." (round 20) | "Less than half the tokens" from round 10. That comparison is withdrawn: the test's `grep` was faulty |
| "With a hosted 35B model, SCMT got 93 of the same 98 right and text search 84, with 18,458 tokens a question instead of 33,898." (round 21) | "SCMT passed round 21." It missed the 10-question mark by one |
| "With DeepSeek V4.1 Flash the result turned round: 74 of 98 with SCMT, 84 with text search." (round 22) | "SCMT helps any model", or quoting rounds 20 and 21 without this one |
| "With Mistral 5 Nano, on 40 of the questions, both ways got 35." (round 23) | Leaving out that it is only 40, or comparing its score with the 98-question rounds |
| "On six projects not used while building, SCMT found 97.5 % of the callers with under 0.1 % wrong; codegraph 89.3 % and 2.5 %, ripwire 90.8 % and 10.1 %." (round 1, Rust and Python, those versions) | "Better than every other tool." Two tools were compared, once |
| "C: 99.97 % of the callers found in three STM32 projects, against gcc's own call graph." (round 4) | "Works for C++." It failed its marks in rounds 5, 6 and 7 |
| "With SCMT, two large models got 96.0 % and 100 % of 58 hard caller questions right." (round 10, SCMT side only) | "SCMT passed round 10." It failed the mark of +10 points for both models |
| "SCMT warns when a list may be incomplete." | "SCMT never misses a caller." It does, sometimes without a warning (section 5) |

**A model is not always needed.** A plain program that copies SCMT's list gets 56 of the 65 "who calls" questions of round 20 right; the model with SCMT got 53 (the 35B model of round 21 got 61, DeepSeek in round 22 got 45).

## 2. All rounds at a glance

"Failed" means a mark set before the test was missed. No mark was changed afterwards. In round 7 the scoring was amended before any code was written, and
both ways are reported: the new projects fail the same marks either way, but mark 8 (projects used while building) passes only with the amended scoring.

| Round | Question | Outcome | Rules, commit |
|---|---|---|---|
| 1 | Is SCMT as good as codegraph and ripwire? | **pass**, all 3 marks | `RULES.md` eefb669, before the tool was written |
| 2 | Can a caller list be trusted, does it warn? | better, **3 marks failed** | `RULES2.md` 8124e05 |
| 3 | Does the fix for `read::<T>()` help on new projects? | no gain, **2 marks failed** | `RULES3.md` a038a58 |
| 4 | C, and search in documents | C passes, **1 mark failed** (length of document answers) | `RULES4.md` 968c910 |
| 5 | Six improvements | 17 of 19 marks pass, **C++ and ESP32 failed** | `RULES5.md` 6c00b54 |
| 6 | C++ test macros and unknown types | **failed**: 1 of 4 new projects passes | `RULES6.md` 75b41a7 |
| 7 | Calls hidden in C++ macros | **failed**: 0 of 4 new projects pass; C++ work stopped | `RULES7.md` ca2a882 |
| 8 | A smaller search model | equal, not better; **2 of 9 marks failed**; kept for its size and speed | `RULES8.md` 4d17597 |
| 9 | Two large offline models, small projects | pilot only, 10 of 10 both ways: too easy | `RULES9.md` 89d1550 |
| 10 | The same models, large projects | **failed** (+9.8 and +3.4 points, +10 needed); comparison withdrawn, `grep` faulty | `RULES10.md` 0800d94 |
| 11 | Two tiny models on this PC | **not useful** | `RULES11.md` 321e390, about a minute after the start |
| 12 | Three more small models and one from round 11 again, SCMT's answer handed over | none useful, best 41 of 58 | `RULES12.md` 689a4f5 |
| 13 | A faster server, with and without a drafter | none useful, best 43 of 58 | `RULES13.md` 841547e |
| 14 | 2B and 4B without thinking | none useful, best 42 of 58 | `RULES14.md` b27cb8e |
| 15 | All setups two more times | none useful in any run | `RULES15.md` b7f989d |
| 16 | 4B with thinking, three times | **useful** in all three runs: 50, 50, 49 of 58 | `RULES16.md` d56855e |
| 17 | The same without SCMT's answer | internal only, not a fair comparison; second half stopped early | `RULES17.md` 03df767 |
| 18 | 4B working alone, 20 questions | 17 against 12; chance 18 %, so only an indication | `RULES18.md` 5754c96 |
| 19 | Three changes to SCMT, five known questions | 4 of 5 right; a check, not a result | `RULES19.md` c42cd6c |
| 20 | 4B working alone, 98 questions | **all marks reached**: 81 against 59 | `RULES20.md` 46e9948 |
| 21 | A hosted 35B model, the 98 questions of round 20 | **failed**: 93 against 84, 10 apart needed | `RULES21.md` a73cd07, after the SCMT half |
| 22 | DeepSeek V4.1 Flash, the same 98 questions | **failed, the other way round**: 74 with SCMT, 84 with text search | `RULES22.md` 6a1ceca, before both halves |
| 23 | Mistral 5 Nano, 40 of the questions | **no marks** (fewer than 98): 35 with SCMT, 35 with text search | `RULES23.md` 98858b9, before both halves; two changes during the first 20, noted in it |

`RULES20.md` still has "DRAFT, not started" in its title. It was approved and committed unchanged before the start; the title was left as it was.

## 3. How it was tested

- **Rules first.** Questions, scoring and pass marks were committed before the counted runs. The one exception is round 11, about a minute late.
- **New projects.** In rounds 1 to 8 the final numbers come from projects that were not used while building. After a round they count as used up.
- **Answer keys from other programs**, not from SCMT: rust-analyzer (Rust), Pyright (Python), the call graph of gcc and g++ (C, C++). The keys carry those programs' mistakes.
- **Strict scoring of the model rounds.** "Who calls": every caller named and none wrong, otherwise the answer is wrong. "Where is the code": one of the accepted places among at most three named. No answer counts as wrong.
- **Same conditions both ways** in round 20: model, server, question, 15 steps, 2,000 tokens a step (thinking included), temperature 0.3, tool results cut at 6,000 characters, 32,768 tokens of context.
  With SCMT: search, callers, callees, impact, path, outline, show, read_file, and no `grep`. Without: grep, list_files, read_file.
- **Frozen program** in round 20: source 9e47827, sha256 `fda78cc3ee3398066905da841a13732238996255caf43115a1193964fcfd7461`, checked at every start.

PC: GTX 1650 with 4 GB, i5-8300H, 18 GB of memory, Linux. Rounds 13 to 20 used `llama-server` from `TheTom/llama-cpp-turboquant` (branch `feature/turboquant-kv-cache`, 205f7cf);
the model of round 20 is Qwen3.5-4B, Q4_K_M, 2,740,937,888 bytes.

## 4. What it cost

Only rounds 9, 10, 21, 22 and 23 used paid models, through OpenRouter. These are the amounts recorded for every single request in `money.jsonl`.

{{money}}

- **${{void_cost}} of round 9 was wasted**: the first pilot was void because the test's `grep` never found anything.
- Request errors in the ledger: {{neterr}}. Providers, with number of requests: {{providers}}.
- The provider and error lines above are about rounds 9 and 10. Round 21 used Venice and Wafer, round 22 Morph only; neither had a failed request. Round 23 used Mistral's zero-data-retention endpoint and had refused requests (section 10).
- Rounds 1 to 8 and 11 to 20 had no model fees: everything ran on this PC. The {{local_runs}} local model runs took {{local_hours}} hours of answering time.
- **Not measured:** electricity, the time of the people involved, and what the use of Claude Code cost, with which the tool and the tests were written.

Round 10, cost of a right answer (58 questions, three times):

{{cost10}}

The text search rows include the runs with the faulty `grep`, so do not quote them against the SCMT rows.

## 5. SCMT itself, without a model (rounds 1 to 8)

### Round 1: against two other tools
Six projects and one set of documents, not used while building, one run. SCMT was called `codemap` then.

| | SCMT | codegraph 1.6.7 | ripwire 0.7.3 |
|---|---|---|---|
| Callers found | **97.5 %** | 89.3 % | 90.8 % |
| Wrong callers | **under 0.1 %** | 2.5 % | 10.1 % |
| Functions with callers where it shows none | **15** | 39 | 32 |
| of these without a warning | **2** | 39 | 31 |
| Code questions, right place in the first 2,500 tokens | 23 of 24 | 15 of 24 | **24 of 24** |
| Document questions, the same | **6 of 10** | 0 of 10 | 4 of 10 |
| Average search answer | **556 tokens** | 3,070 | 2,829 |

codegraph was scored on the links in its database, so a warning in its text answers would not be counted. The search part is a tie with ripwire at that length.
Per language and project: [`bench/RESULTS-heldout.txt`](bench/RESULTS-heldout.txt).

### Rust and Python, rounds 2, 3 and 5
Seven, eight and eight new projects. "Before" and "after" are SCMT without and with the change of that round.

{{early}}

### C and C++, rounds 4 to 7
Against the call graph of gcc and g++. Marks: C at least 95 % found, below 1 % wrong; C++ at least 95 % found, at most 2 % wrong; silently incomplete at most 1 % (C) and 3 % (C++).

{{cpp}}

**C lists are close to complete.** Together the three STM32 projects have 0.72 % wrong callers, inside the limit; program03 alone is over it with 1.08 %, all from the preprocessor (round 5 brought the 22 down to 3). **C++ lists are not**: only SQLiteCpp and two very small ESP32 libraries plus HTTPClient are inside all three limits. Round 5 also checked a fourth STM32 project: 445 of 445 callers, 0 wrong.
A weakness of the C++ key: g++ merges `always_inline` functions into their callers. In `benchmark` 384 of the 707 missed callers are of this kind and SCMT's answer is right; without them it is about 69 %, still a fail.

### Search, round 8
75 new questions: 47 right in the first three places with the old search model, 47 with the new one (code 30 and 31 of 50, documents 17 and 16 of 25). The program shrank from 40.9 to 27.6 MB.

**All misses of these rounds, by function name:** [`bench/FAILED.md`](bench/FAILED.md). The full text with every mark: [`REPORT.md`](REPORT.md).

## 6. Models using SCMT (rounds 9 to 23)

### Every setup and every repeat
"Text search" in rounds 11 (handed) and 17 means raw `grep` lines handed over, which cannot answer most questions. Rows with fewer than 58 questions in rounds 12, 14 and 17 were stopped early.
Round 10 shows all 60 questions here; the published 58 leave out two with a wrong key.

{{all}}

Setups of rounds 12 to 17: `solo` = Qwen3.5-2B, thinking, TurboQuant; `plain` = the same without TurboQuant; `spec` = with a 0.8B drafter; `ollama` = Qwen3.5-2B on Ollama;
`2b-off` and `4b-solo` = 2B and 4B without thinking; `4b-spec` = 4B without thinking, with drafter; `4b-think` = 4B with thinking; `noscmt` = `grep` lines in place of SCMT's answer.

### Round 10: questions that were not right every time
{{r10}}

All other questions were right three times out of three, for both models and both ways. The text columns include the runs with the faulty `grep`.

### Rounds 11 to 16: SCMT's answer handed over, by question
Right / asked. The best setup, 4B with thinking (149 of 174), never got these right: {{never4b}}.
A program that copies SCMT's answer without a model gets 50 of the 58.

{{handed}}

### Round 18: 20 questions, both ways
{{r18}}

### Round 19: five known questions after three changes
{{r19}}

`common-naga-1` was failed all three times here and once in round 18.

## 7. Round 20 in full
196 runs, {{r20hours}} hours, no failed request.

### SCMT's 17 failures
{{r20scmtfail}}

In 2 of the 12 "who calls" failures SCMT's own list had a gap. In 6 it was right but names an inner function in full (`Axes.errorbar._upcast_err`) where the question wants the outer one.
In 4 the list was right and the model spoiled it.

### Text search's 39 failures
{{r20textfail}}

### All 98 questions
{{r20}}

### After round 20
The gap was closed in 7ee5d45: Rust code inside blocks such as `cfg_rt! { ... }` is read, and a call counts for every `#[cfg]` version of a function.
With outer names filled in by a program, SCMT's lists are now right on 65 of the 65 "who calls" questions, 63 before ([`bench/all65.py`](bench/all65.py)). **These questions showed the fault, so this is no fresh test, and round 20 stays at 81 of 98.**
On the 58 older questions: 51 right, 50 before; 581 of 588 callers, 579 before; but 12 named wrongly, 9 before. The 3 new ones come from one question, `common-tokio-2`, whose name now stands for more than one version. SCMT's own tests: 33 pass.

## 8. Round 21: the same 98 questions with a larger model

Qwen4-35B-A3B through OpenRouter (8-bit providers), thinking on, with round 20's instructions, scoring and limits, the frozen SCMT of round 20, one run a question.
**The SCMT half ran first, on 28 December 2026, without rules committed beforehand, and its 93 was known when the marks were set.** `RULES21.md` was then committed before the first text search request.
So this round is weaker evidence than round 20.

{{r21sum}}

Only SCMT was right on 11 questions, only text search on 2 (two-sided sign test {{r21p}}). The mark was SCMT right on at least 10 more; it was 9, so **the mark failed**, and the sign test does not change that.
On the large projects the whole difference of 6 comes from naga; matplotlib, sqlalchemy and tokio together were level.

### SCMT's 5 failures
{{r21scmtfail}}

Text search's 14 failures are in [`bench/FAILED.md`](bench/FAILED.md). Short result: [`bench/results21/RESULT.md`](bench/results21/RESULT.md).

## 9. Round 22: the same 98 questions with DeepSeek V4.1 Flash

`deepseek/deepseek-v4.1-flash-1214` through OpenRouter, with the instructions, scoring, limits and frozen SCMT of round 20. `RULES22.md` was committed before the first request of either way.

{{r22sum}}

Only SCMT was right on 4 questions, only text search on 14 (two-sided sign test 0.031). **The mark failed, and text search was ahead by 10.**

### What was seen in SCMT's 24 failures
- **22 of the 24 had already asked for and received a caller list.** Over the {{r22lists}} SCMT runs with such a list, the model made a median of {{r22after}} more tool calls after the first one, often looking for test files that are not in the project copy, and ran into the 15 steps.
- **The SCMT tool set had no `list_files` tool; the text search set had one.** So the model could not easily see that a file is missing. **Whether this caused the loss was not tested.** Rounds 20 and 21 used the same tool sets, and SCMT was ahead there.
- The only tool errors seen were reads of files that do not exist.

{{r22fail}}

Short result: [`bench/results22/RESULT.md`](bench/results22/RESULT.md). Text search's failures are in [`bench/FAILED.md`](bench/FAILED.md).

## 10. Round 23: 40 questions with Mistral 5 Nano

**Read this first: 40 questions, not 98.** There are no pass marks. All 20 "where is the code" questions are from small projects. Do not set the 35 of 40 beside the scores out of 98.

`mistralai/mistral-5-nano` through OpenRouter (`mistral/zdr`), with round 22's questions, instructions, scoring, limits and frozen SCMT. The first 20 questions cost $0.031 both ways, which projected to $0.38 for all 98, over the $0.31 limit set in `RULES23.md` beforehand, so 20 "who calls" questions were added instead (10 small, 10 large).

{{r23sum}}

Only SCMT was right on 3 questions, only text search on 3. **SCMT gave no gain here**, and used more tokens, steps and money.

### Parameter limits of this model
These differ from the other rounds:
- **No temperature and no top_k:** the model does not accept them, so it ran on its own defaults.
- **No top_p either:** the provider refused it with thinking on (HTTP 400: "top_p is controlled by reasoning_effort"). Found on the first try, before any run had a result.
- **No empty reply in the history:** the provider refused one (HTTP 400), so `(no reply)` was sent in its place. Found after 9 runs; those stayed, and the refused run was run again.

Both changes are written in [`bench/RULES23.md`](bench/RULES23.md). Short result: [`bench/results23/RESULT.md`](bench/results23/RESULT.md).

## 11. The thinking logs

| What | Where |
|---|---|
| Round 20, all 1,323 steps, {{thchars}} characters | [`bench/results20/thinking.jsonl`](bench/results20/thinking.jsonl) |
| The thinking in SCMT's 17 failures, readable | [`bench/thinking-scmt-failures.md`](bench/thinking-scmt-failures.md) |
| The thinking in text search's 39 failures, readable | [`bench/thinking-text-failures.md`](bench/thinking-text-failures.md) |
| Round 21, both halves | [`bench/results21/thinking-scmt.jsonl`](bench/results21/thinking-scmt.jsonl), [`thinking.jsonl`](bench/results21/thinking.jsonl) |
| Round 23, both ways | [`bench/results23/thinking.jsonl`](bench/results23/thinking.jsonl) |
| Round 22, both ways | [`bench/results22/thinking.jsonl`](bench/results22/thinking.jsonl) |
| Rounds 9 and 10, thinking of the paid models | inside the talks, field `reasoning_details`: `bench/logs/results9*-talk.tar.zst`, `results10-talk.tar.zst` |
| Every question, tool call and tool result of rounds 9 to 23 | [`bench/logs/`](bench/logs/README.md) |

**Rounds 11 to 19 have no thinking text.** The test script did not store it, only its length, and it cannot be recovered. Round 20 was the first local round to store it.

## 12. Mistakes made, and what was done

| Round | Mistake | What was done |
|---|---|---|
| 1 | An early version used 12 GB on scipy and the PC ran out of memory | fixed, 0.9 GB; test runs got a hard limit |
| 1 | A fault in the answer key | repaired in a commit of its own (bdbb881) |
| 5 to 7 | The first two C++ development projects were fitted too closely: 99.8 % there, 56 to 91 % on new ones | reported as failed; C++ is called experimental |
| 9 | The test's `grep` never found anything | pilot void, ${{void_cost}} lost, repeated |
| 10 | `grep` gave "nothing found" when a model filtered by path: 303 searches in 105 of 174 Qwen4 runs, 70 in 32 of 174 Glimmer runs | comparison with text search withdrawn; repaired for all later rounds |
| 10 | Two questions had a wrong key (`common-tokio-4`, `common-sqlalchemy-2`) | dropped for both ways, both counts published |
| 10 | Two draws of questions were discarded before any use | noted |
| 11 | Rules committed about a minute after the start | noted |
| 11 | The program that copies SCMT's answer was first counted as 25 of 58 | reading fault repaired: 50 of 58 |
| 14 | Its numbers were counted twice in a report | corrected (fa215c1) |
| 16 | The first start was stopped by a wrong check | before any counted question; started again |
| 17 | Raw `grep` lines cannot answer most of the questions | called internal only, stopped early |
| 11 to 19 | The thinking text was not stored | cannot be repaired; stored from round 20 on |
| 20 | The report first said SCMT's list was not fully right in 8 failures | checked again: 2 real gaps, corrected |
| 20 | `RULES20.md` and the first report said larger models had answered all 98 questions in rounds 9 and 10. The run files show that is true only for the 48 on large projects | corrected here and in the report; the rules stay as approved. No score changes |
| 21 | The SCMT half was run before any rules for the round were written | said with the result; rules committed before the text search half |

## 13. How far to trust this

- **SCMT, the questions, the scoring and this report were made with Claude Code, for this project.** Fixing the rules first limits the bias, it does not remove it. Nobody outside has repeated the tests.
- **Round 20 is one run of one small model.** The 98 questions are new for this model working alone, but not new to SCMT.
  The 50 on small projects had never been put to a model, but SCMT itself was measured on them or on the same projects in rounds 2 to 8, and the 33 "where is the code" ones come from the round 8 questions that
  helped choose its search model. The 48 on large projects were answered by the two large models in round 10 and used in rounds 11 to 17 with SCMT's answer handed over; SCMT's answers to them were also
  compared before and after the changes of round 19.
- **Round 21 is one run of one hosted model**, and only its second half was run under committed rules.
- **The result depends on the model.** SCMT was ahead with Qwen 4B (81 to 59) and Qwen 35B (93 to 84) and behind with DeepSeek V4.1 Flash (74 to 84), one run each. With Mistral 5 Nano it tied, on 40 questions.
- **naga gives 13 of the 22 questions of difference.** Without it SCMT is still ahead, 66 to 57 of 82.
- **All large-project questions are "who calls"**, on tokio, naga, matplotlib and sqlalchemy, and were chosen to be hard for text search. "Where is the code" was a tie, 28 of 33 each.
- **Not tested:** whether SCMT makes a coding assistant better at real work such as fixing or writing code, and any language other than the four.
- **The counting is checked, the world is not.** The checks show that the tables follow from the saved answers. They cannot show that every answer key is right; two wrong keys were found, and there may be more.

## 14. Where everything is, and how to repeat it

| What | Where |
|---|---|
| Every failed model run by name ({{nfail}}), and the missed functions of rounds 1 to 8 as far as they were saved | [`bench/FAILED.md`](bench/FAILED.md) |
| Raw results of the model rounds | `bench/results9/` to `bench/results23/`, `runs.jsonl` and `money.jsonl` |
| Raw results of rounds 1 to 8 | `bench/RESULTS-heldout.txt`, `bench/results2/` to `bench/results8/`, `bench/names/` |
| Questions and answer keys | `bench/questions*.py`, `bench/questions10.json`, `bench/keys/` |
| Full talks and server logs | `bench/logs/`, with checksums |
| Earlier reports | [`REPORT.md`](REPORT.md), [`TEST-REPORT.md`](TEST-REPORT.md), [`TEST-REPORT-LOCAL.md`](TEST-REPORT-LOCAL.md), [`TEST-REPORT-LOCAL-2.md`](TEST-REPORT-LOCAL-2.md) |

Make this report again from the raw data:

```bash
python3 bench/fullreport.py
```

Repeating the tests themselves also needs the source code of the tested projects (`bench/work/`, 1.2 GB, not in the repository; most of it was copied from libraries installed on the test PC by `bench/prepare*.py`, which name the versions; the downloads are listed in
`REPORT.md` round 5 and in `downloads.txt` of rounds 6 and 7) and, for rounds 11 to 20, the models and the server.

**Names in the lists:** round 1 and the document questions of round 4 saved only totals. Their failures were listed again on 26 December 2026 with the frozen builds of that time, and all totals came out the same.
Some older score files cut long lists; `bench/FAILED.md` says where.
