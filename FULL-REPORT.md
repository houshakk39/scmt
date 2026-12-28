# SCMT: the full report

All 23 test rounds, 24 to 28 December 2026: what was tested, how, what came out, what it cost, every failure by name, and what was thrown away and why.

SCMT is a command line tool and MCP server that reads source code (Rust, Python, C, C++, Markdown) and answers "who calls this function" and "where is the code
that does this", offline and without an index.

Every total of rounds 9 to 23 is counted by a script ([`bench/fullreport.py`](bench/fullreport.py)) from the saved answers of all 3,332 model runs. The script scores every saved
answer again, compares it with the saved verdict, and compares the totals with the ones published earlier. It stops at the first difference; 12,786 comparisons passed.
For rounds 1 to 8 it checks the main totals against the saved score files; other details of those rounds are quoted from [`REPORT.md`](REPORT.md).

## 1. The short version

**Main result (round 20).** A small offline model (Qwen3.5-4B on a 4 GB graphics card) answered 98 questions about code twice, once with SCMT's tools and once with
text search and file reading. Rules, questions and pass marks were committed before the first question.

|  | With SCMT | Text search and file reading |
|---|---|---|
| **All** | 81 of 98 | 59 of 98 |
| Small projects | 44 of 50 | 44 of 50 |
| Large projects | 37 of 48 | 15 of 48 |
| "Where is the code" | 28 of 33 | 28 of 33 |
| "Who calls" | 53 of 65 | 31 of 65 |
| naga | 15 of 16 | 2 of 16 |
| matplotlib | 8 of 11 | 5 of 11 |
| sqlalchemy | 9 of 12 | 5 of 12 |
| tokio | 5 of 9 | 3 of 9 |
| Callers found | 512 of 549 | 223 of 549 |
| Wrong callers | 7 | 35 |
| No answer | 4 | 22 |
| Seconds a question, average / median | 72.4 / 41.7 | 171.2 / 94.7 |
| Tokens a question | 12,837 | 43,928 |
| Tool calls a question, without `answer` | 3.6 | 11.5 |
| Malformed tool calls | 0 | 5 |
| 95 % range of the share right (Wilson) | 74 to 89 % | 50 to 69 % |

28 questions were right only with SCMT, 6 only with text search. If both ways were equally good, a split this uneven would come up by chance in 0.020 % of cases.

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

| Round | Model | Requests | Tokens read | Tokens written | Paid |
|---|---|---|---|---|---|
| 9 | Qwen4 35B | 210 | 1,112,126 | 33,459 | $0.0219 |
| 9 | Muse Glimmer 1.5 | 223 | 1,331,431 | 35,085 | $0.1763 |
| 10 | Qwen4 35B | 2656 | 20,151,905 | 704,898 | $0.3390 |
| 10 | Muse Glimmer 1.5 | 2328 | 16,760,761 | 591,430 | $2.4200 |
| 21 | Qwen4 35B | 1,082 | 4,941,506 | 189,391 | $0.1275 |
| 22 | DeepSeek V4.1 Flash 1214 | 1,583 | 11,370,847 | 406,669 | $0.2961 |
| 23 | Mistral 5 Nano | 569 | 3,619,617 | 157,327 | $0.1408 |
| **9, 10, 21, 22, 23** | **all** | **8,651** | **59,288,193** | **2,118,259** | **$3.5217** |

- **$0.1397 of round 9 was wasted**: the first pilot was void because the test's `grep` never found anything.
- Request errors in the ledger: none. Providers, with number of requests: Qwen4: Darkbloom (1,800), PrimeIntellect (950), Venice (116); Glimmer: Inworld (1,002), Io Net (567), DeepInfra (530), PrimeIntellect (452).
- The provider and error lines above are about rounds 9 and 10. Round 21 used Venice and Wafer, round 22 Morph only; neither had a failed request. Round 23 used Mistral's zero-data-retention endpoint and had refused requests (section 10).
- Rounds 1 to 8 and 11 to 20 had no model fees: everything ran on this PC. The 2,060 local model runs took 23.1 hours of answering time.
- **Not measured:** electricity, the time of the people involved, and what the use of Claude Code cost, with which the tool and the tests were written.

Round 10, cost of a right answer (58 questions, three times):

| Model | Way | Right | Paid | A question | A right answer | Tokens a question |
|---|---|---|---|---|---|---|
| Qwen4 35B | SCMT | 167 of 174 | $0.1303 | $0.00075 | $0.00078 | 35,805 |
| Qwen4 35B | text search | 150 of 174 | $0.1964 | $0.00113 | $0.00131 | 79,977 |
| Muse Glimmer 1.5 | SCMT | 174 of 174 | $0.8394 | $0.00482 | $0.00482 | 30,741 |
| Muse Glimmer 1.5 | text search | 168 of 174 | $1.5018 | $0.00863 | $0.00894 | 65,820 |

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

| Round | Version | Callers found | Wrong callers | Callers missed without a warning |
|---|---|---|---|---|
| 2 | before | 98.2 % | 1.10 % | 35 |
| 2 | **after** | 98.5 % | 1.09 % | 23 |
| 3 | before | 97.8 % | 0.69 % | 20 |
| 3 | **after** | 97.8 % | 0.69 % | 20 |
| 5 | before | 95.4 % | 1.48 % | 57 |
| 5 | **after** | 98.8 % | 1.43 % | 10 |

### C and C++, rounds 4 to 7
Against the call graph of gcc and g++. Marks: C at least 95 % found, below 1 % wrong; C++ at least 95 % found, at most 2 % wrong; silently incomplete at most 1 % (C) and 3 % (C++).

| Round | Project, not used while building | Answers | Callers found | Wrong callers | Silently incomplete answers |
|---|---|---|---|---|---|
| 4, C | program03 | 1611 | 2011 of 2011 = 100.00% | 22 of 2045 = 1.08% | 0 of 1611 = 0.00% |
| 4, C | program04 | 689 | 634 of 634 = 100.00% | 0 of 634 = 0.00% | 0 of 689 = 0.00% |
| 4, C | program05 | 450 | 366 of 367 = 99.73% | 0 of 366 = 0.00% | 0 of 450 = 0.00% |
| 5, C++ | jsoncpp | 289 | 1152 of 1266 = 91.00% | 32 of 1217 = 2.63% | 17 of 289 = 5.88% |
| 5, C++ | yaml-cpp | 562 | 2161 of 3850 = 56.13% | 2 of 2164 = 0.09% | 16 of 562 = 2.85% |
| 5, C++ | leveldb | 987 | 2029 of 2480 = 81.81% | 9 of 2260 = 0.40% | 55 of 987 = 5.57% |
| 5, C++ | ESP32 WiFi | 174 | 181 of 183 = 98.91% | 9 of 218 = 4.13% | 2 of 174 = 1.15% |
| 5, C++ | ESP32 Update | 31 | 32 of 32 = 100.00% | 0 of 32 = 0.00% | 0 of 31 = 0.00% |
| 5, C++ | ESP32 Preferences | 38 | 14 of 14 = 100.00% | 0 of 14 = 0.00% | 0 of 38 = 0.00% |
| 5, C++ | ESP32 HTTPClient | 49 | 61 of 61 = 100.00% | 1 of 64 = 1.56% | 0 of 49 = 0.00% |
| 6, C++ | re2 | 1140 | 2629 of 2826 = 93.03% | 41 of 2678 = 1.53% | 41 of 1140 = 3.60% |
| 6, C++ | SQLiteCpp | 89 | 517 of 518 = 99.81% | 2 of 523 = 0.38% | 1 of 89 = 1.12% |
| 6, C++ | cxxopts | 602 | 1091 of 1243 = 87.77% | 39 of 1152 = 3.39% | 7 of 602 = 1.16% |
| 6, C++ | benchmark | 492 | 719 of 1426 = 50.42% | 10 of 738 = 1.36% | 25 of 492 = 5.08% |
| 7, C++ | snappy | 164 | 250 of 312 = 80.13% | 1 of 254 = 0.39% | 3 of 164 = 1.83% |
| 7, C++ | double-conversion | 309 | 943 of 959 = 98.33% | 85 of 1029 = 8.26% | 2 of 309 = 0.65% |
| 7, C++ | CLI11 | 514 | 4210 of 4385 = 96.01% | 15 of 4248 = 0.35% | 18 of 514 = 3.50% |
| 7, C++ | spdlog | 652 | 1289 of 1669 = 77.23% | 65 of 1369 = 4.75% | 6 of 652 = 0.92% |

**C lists are close to complete.** Together the three STM32 projects have 0.72 % wrong callers, inside the limit; program03 alone is over it with 1.08 %, all from the preprocessor (round 5 brought the 22 down to 3). **C++ lists are not**: only SQLiteCpp and two very small ESP32 libraries plus HTTPClient are inside all three limits. Round 5 also checked a fourth STM32 project: 445 of 445 callers, 0 wrong.
A weakness of the C++ key: g++ merges `always_inline` functions into their callers. In `benchmark` 384 of the 707 missed callers are of this kind and SCMT's answer is right; without them it is about 69 %, still a fail.

### Search, round 8
75 new questions: 47 right in the first three places with the old search model, 47 with the new one (code 30 and 31 of 50, documents 17 and 16 of 25). The program shrank from 40.9 to 27.6 MB.

**All misses of these rounds, by function name:** [`bench/FAILED.md`](bench/FAILED.md). The full text with every mark: [`REPORT.md`](REPORT.md).

## 6. Models using SCMT (rounds 9 to 23)

### Every setup and every repeat
"Text search" in rounds 11 (handed) and 17 means raw `grep` lines handed over, which cannot answer most questions. Rows with fewer than 58 questions in rounds 12, 14 and 17 were stopped early.
Round 10 shows all 60 questions here; the published 58 leave out two with a wrong key.

| Round | Model or setup | Way | Repeat | Right | Callers found | Wrong callers | No answer | Tokens a question | Seconds, average / median |
|---|---|---|---|---|---|---|---|---|---|
| 9, void | Muse Glimmer 1.5 (paid) | SCMT | 0 | 10 of 10 | 8 of 8 | 0 | 0 | 13,321 | 4 / 3 |
| 9, void | Muse Glimmer 1.5 (paid) | text search | 0 | 9 of 10 | 8 of 8 | 0 | 1 | 90,411 | 10 / 10 |
| 9, void | Qwen4 35B (paid) | SCMT | 0 | 10 of 10 | 8 of 8 | 0 | 0 | 8,676 | 5 / 5 |
| 9, void | Qwen4 35B (paid) | text search | 0 | 8 of 10 | 8 of 8 | 0 | 0 | 86,332 | 19 / 15 |
| 9 | Muse Glimmer 1.5 (paid) | SCMT | 0 | 10 of 10 | 8 of 8 | 0 | 0 | 14,987 | 4 / 3 |
| 9 | Muse Glimmer 1.5 (paid) | text search | 0 | 10 of 10 | 8 of 8 | 0 | 0 | 17,932 | 4 / 4 |
| 9 | Qwen4 35B (paid) | SCMT | 0 | 10 of 10 | 8 of 8 | 0 | 0 | 10,118 | 5 / 4 |
| 9 | Qwen4 35B (paid) | text search | 0 | 10 of 10 | 8 of 8 | 0 | 0 | 9,432 | 5 / 5 |
| 10 | Muse Glimmer 1.5 (paid) | SCMT | 0 | 58 of 60 | 599 of 599 | 3 | 0 | 30,839 | 10 / 8 |
| 10 | Muse Glimmer 1.5 (paid) | SCMT | 1 | 58 of 60 | 599 of 599 | 3 | 0 | 29,774 | 9 / 8 |
| 10 | Muse Glimmer 1.5 (paid) | SCMT | 2 | 58 of 60 | 599 of 599 | 3 | 0 | 31,823 | 9 / 8 |
| 10 | Muse Glimmer 1.5 (paid) | text search | 0 | 56 of 60 | 586 of 599 | 4 | 1 | 63,406 | 12 / 9 |
| 10 | Muse Glimmer 1.5 (paid) | text search | 1 | 55 of 60 | 595 of 599 | 4 | 0 | 69,380 | 9 / 8 |
| 10 | Muse Glimmer 1.5 (paid) | text search | 2 | 57 of 60 | 599 of 599 | 4 | 0 | 63,982 | 9 / 7 |
| 10 | Qwen4 35B (paid) | SCMT | 0 | 56 of 60 | 596 of 599 | 4 | 0 | 33,485 | 15 / 11 |
| 10 | Qwen4 35B (paid) | SCMT | 1 | 56 of 60 | 597 of 599 | 5 | 0 | 35,115 | 14 / 11 |
| 10 | Qwen4 35B (paid) | SCMT | 2 | 55 of 60 | 588 of 599 | 15 | 0 | 38,733 | 16 / 13 |
| 10 | Qwen4 35B (paid) | text search | 0 | 49 of 60 | 513 of 599 | 4 | 4 | 75,994 | 18 / 13 |
| 10 | Qwen4 35B (paid) | text search | 1 | 48 of 60 | 551 of 599 | 8 | 4 | 88,099 | 18 / 12 |
| 10 | Qwen4 35B (paid) | text search | 2 | 53 of 60 | 541 of 599 | 23 | 2 | 76,186 | 17 / 11 |
| 11/easy | qwen2.5-coder:3b | SCMT | 0 | 2 of 10 | 0 of 8 | 2 | 3 | 39,915 | 59 / 33 |
| 11/easy | qwen2.5-coder:3b | text search | 0 | 0 of 10 | 0 of 8 | 5 | 0 | 18,462 | 31 / 18 |
| 11/easy | qwen3:1.7b | SCMT | 0 | 1 of 10 | 0 of 8 | 5 | 0 | 4,769 | 23 / 17 |
| 11/easy | qwen3:1.7b | text search | 0 | 0 of 10 | 0 of 8 | 5 | 0 | 6,420 | 34 / 39 |
| 11/hard | qwen2.5-coder:3b | SCMT | 0 | 0 of 10 | 17 of 89 | 35 | 0 | 35,654 | 92 / 22 |
| 11/hard | qwen2.5-coder:3b | text search | 0 | 0 of 10 | 1 of 89 | 138 | 0 | 49,777 | 176 / 36 |
| 11/hard | qwen3:1.7b | SCMT | 0 | 0 of 10 | 0 of 89 | 50 | 2 | 11,832 | 56 / 48 |
| 11/hard | qwen3:1.7b | text search | 0 | 0 of 10 | 0 of 89 | 12 | 2 | 7,889 | 62 / 64 |
| 11/handed | qwen2.5-coder:3b | SCMT | 0 | 18 of 58 | 317 of 588 | 64 | 0 | 663 | 6 / 5 |
| 11/handed | qwen2.5-coder:3b | text search | 0 | 0 of 58 | 2 of 588 | 606 | 0 | 1,502 | 9 / 7 |
| 11/handed | qwen3:1.7b | SCMT | 0 | 14 of 58 | 283 of 588 | 261 | 0 | 1,554 | 18 / 16 |
| 11/handed | qwen3:1.7b | text search | 0 | 0 of 58 | 2 of 588 | 338 | 4 | 4,160 | 42 / 31 |
| 12 | granite-16k | SCMT | 0 | 4 of 7 | 18 of 25 | 0 | 3 | 5,672 | 330 / 352 |
| 12 | granite-6k | SCMT | 0 | 24 of 58 | 143 of 588 | 1 | 33 | 5,796 | 107 / 144 |
| 12 | qwen3-1.7b | SCMT | 0 | 13 of 58 | 247 of 588 | 369 | 0 | 1,774 | 36 / 26 |
| 12 | qwen3-4b | SCMT | 0 | 7 of 8 | 25 of 27 | 0 | 1 | 3,729 | 528 / 512 |
| 12 | qwen3.5-2b | SCMT | 0 | 41 of 58 | 471 of 588 | 60 | 1 | 1,464 | 36 / 32 |
| 13 | ollama | SCMT | 0 | 31 of 58 | 387 of 588 | 240 | 1 | 1,714 | 36 / 26 |
| 13 | plain | SCMT | 0 | 42 of 58 | 490 of 588 | 62 | 1 | 1,678 | 16 / 12 |
| 13 | solo | SCMT | 0 | 43 of 58 | 530 of 588 | 53 | 0 | 1,696 | 16 / 12 |
| 13 | spec | SCMT | 0 | 38 of 58 | 465 of 588 | 103 | 1 | 1,718 | 21 / 14 |
| 14 | 2b-off | SCMT | 0 | 31 of 58 | 444 of 588 | 53 | 6 | 1,633 | 12 / 8 |
| 14 | 4b-solo | SCMT | 0 | 42 of 58 | 572 of 588 | 16 | 0 | 862 | 9 / 10 |
| 14 | 4b-spec | SCMT | 0 | 21 of 28 | 117 of 120 | 9 | 0 | 668 | 6 / 6 |
| 15 | 2b-off | SCMT | 1 | 26 of 58 | 474 of 588 | 101 | 3 | 1,592 | 11 / 8 |
| 15 | 2b-off | SCMT | 2 | 25 of 58 | 385 of 588 | 138 | 9 | 1,756 | 13 / 8 |
| 15 | 4b-solo | SCMT | 1 | 40 of 58 | 579 of 588 | 17 | 0 | 865 | 9 / 10 |
| 15 | 4b-solo | SCMT | 2 | 40 of 58 | 577 of 588 | 20 | 0 | 865 | 9 / 10 |
| 15 | ollama | SCMT | 1 | 39 of 58 | 467 of 588 | 101 | 1 | 1,767 | 37 / 26 |
| 15 | ollama | SCMT | 2 | 41 of 58 | 481 of 588 | 118 | 1 | 1,603 | 33 / 25 |
| 15 | plain | SCMT | 1 | 40 of 58 | 530 of 588 | 32 | 0 | 1,784 | 17 / 12 |
| 15 | plain | SCMT | 2 | 43 of 58 | 519 of 588 | 104 | 0 | 1,713 | 16 / 12 |
| 15 | solo | SCMT | 1 | 39 of 58 | 502 of 588 | 77 | 0 | 1,463 | 14 / 12 |
| 15 | solo | SCMT | 2 | 43 of 58 | 523 of 588 | 13 | 1 | 1,563 | 15 / 12 |
| 15 | spec | SCMT | 1 | 40 of 58 | 509 of 588 | 133 | 0 | 1,589 | 19 / 15 |
| 15 | spec | SCMT | 2 | 35 of 58 | 408 of 588 | 188 | 1 | 1,594 | 20 / 15 |
| 16 | 4b-think | SCMT | 0 | 50 of 58 | 564 of 588 | 19 | 0 | 1,500 | 28 / 25 |
| 16 | 4b-think | SCMT | 1 | 50 of 58 | 581 of 588 | 9 | 0 | 1,473 | 28 / 26 |
| 16 | 4b-think | SCMT | 2 | 49 of 58 | 580 of 588 | 9 | 0 | 1,516 | 29 / 25 |
| 17 | 4b-off-noscmt | text search | 0 | 0 of 58 | 4 of 588 | 276 | 0 | 1,667 | 12 / 9 |
| 17 | 4b-think-noscmt | text search | 0 | 0 of 12 | 0 of 51 | 39 | 2 | 5,650 | 89 / 40 |
| 18 | Qwen3.5-4B, thinking | SCMT | 0 | 17 of 20 | 97 of 97 | 29 | 0 | 16,852 | 129 / 70 |
| 18 | Qwen3.5-4B, thinking | text search | 0 | 12 of 20 | 59 of 97 | 5 | 3 | 34,540 | 180 / 61 |
| 19 | Qwen3.5-4B, thinking | SCMT | 0 | 4 of 5 | 49 of 51 | 0 | 1 | 22,168 | 122 / 100 |
| 19 | Qwen3.5-4B, thinking | SCMT | 1 | 0 of 1 | 2 of 2 | 1 | 0 | 33,943 | 276 / 276 |
| 19 | Qwen3.5-4B, thinking | SCMT | 2 | 0 of 1 | 1 of 2 | 0 | 0 | 18,191 | 153 / 153 |
| 20 | Qwen3.5-4B, thinking | SCMT | 0 | 81 of 98 | 512 of 549 | 7 | 4 | 12,837 | 72 / 42 |
| 20 | Qwen3.5-4B, thinking | text search | 0 | 59 of 98 | 223 of 549 | 35 | 22 | 43,928 | 171 / 95 |
| 21 | Qwen4 35B (paid, hosted) | SCMT | 0 | 93 of 98 | 546 of 549 | 3 | 0 | 18,458 | 10 / 8 |
| 21 | Qwen4 35B (paid, hosted) | text search | 0 | 84 of 98 | 482 of 549 | 22 | 3 | 33,898 | 13 / 8 |
| 22 | DeepSeek V4.1 Flash (paid, hosted) | SCMT | 0 | 74 of 98 | 313 of 549 | 1 | 21 | 66,213 | 18 / 14 |
| 22 | DeepSeek V4.1 Flash (paid, hosted) | text search | 0 | 84 of 98 | 374 of 549 | 2 | 11 | 53,965 | 16 / 11 |
| 23 | Mistral 5 Nano (paid, hosted) | SCMT | 0 | 35 of 40 | 90 of 128 | 0 | 5 | 56,237 | 15 / 11 |
| 23 | Mistral 5 Nano (paid, hosted) | text search | 0 | 35 of 40 | 90 of 128 | 1 | 2 | 37,494 | 11 / 7 |

Setups of rounds 12 to 17: `solo` = Qwen3.5-2B, thinking, TurboQuant; `plain` = the same without TurboQuant; `spec` = with a 0.8B drafter; `ollama` = Qwen3.5-2B on Ollama;
`2b-off` and `4b-solo` = 2B and 4B without thinking; `4b-spec` = 4B without thinking, with drafter; `4b-think` = 4B with thinking; `noscmt` = `grep` lines in place of SCMT's answer.

### Round 10: questions that were not right every time
| Question | Qwen4, SCMT | Qwen4, text | Glimmer, SCMT | Glimmer, text |
|---|---|---|---|---|
| `common-naga-4` | 3 of 3 | 1 of 3 | 3 of 3 | 1 of 3 |
| `common-naga-9` | 3 of 3 | 2 of 3 | 3 of 3 | 3 of 3 |
| `common-sqlalchemy-2` (wrong key, dropped) | 0 of 3 | 0 of 3 | 0 of 3 | 0 of 3 |
| `common-tokio-4` (wrong key, dropped) | 0 of 3 | 0 of 3 | 0 of 3 | 0 of 3 |
| `common-tokio-5` | 2 of 3 | 0 of 3 | 3 of 3 | 3 of 3 |
| `common-tokio-6` | 3 of 3 | 3 of 3 | 3 of 3 | 2 of 3 |
| `common-tokio-7` | 3 of 3 | 2 of 3 | 3 of 3 | 3 of 3 |
| `many-matplotlib-7` | 2 of 3 | 3 of 3 | 3 of 3 | 3 of 3 |
| `many-matplotlib-8` | 3 of 3 | 1 of 3 | 3 of 3 | 3 of 3 |
| `many-matplotlib-9` | 3 of 3 | 2 of 3 | 3 of 3 | 3 of 3 |
| `many-naga-1` | 3 of 3 | 1 of 3 | 3 of 3 | 1 of 3 |
| `many-naga-3` | 3 of 3 | 2 of 3 | 3 of 3 | 3 of 3 |
| `many-naga-4` | 3 of 3 | 2 of 3 | 3 of 3 | 3 of 3 |
| `many-naga-6` | 3 of 3 | 3 of 3 | 3 of 3 | 2 of 3 |
| `many-naga-7` | 3 of 3 | 0 of 3 | 3 of 3 | 3 of 3 |
| `many-naga-8` | 3 of 3 | 1 of 3 | 3 of 3 | 3 of 3 |
| `many-sqlalchemy-1` | 2 of 3 | 3 of 3 | 3 of 3 | 3 of 3 |
| `many-sqlalchemy-2` | 3 of 3 | 2 of 3 | 3 of 3 | 3 of 3 |
| `many-sqlalchemy-4` | 3 of 3 | 2 of 3 | 3 of 3 | 3 of 3 |
| `many-sqlalchemy-6` | 0 of 3 | 3 of 3 | 3 of 3 | 3 of 3 |
| `many-sqlalchemy-7` | 3 of 3 | 2 of 3 | 3 of 3 | 3 of 3 |
| `many-tokio-2` | 2 of 3 | 1 of 3 | 3 of 3 | 3 of 3 |

All other questions were right three times out of three, for both models and both ways. The text columns include the runs with the faulty `grep`.

### Rounds 11 to 16: SCMT's answer handed over, by question
Right / asked. The best setup, 4B with thinking (149 of 174), never got these right: `common-sqlalchemy-3`, `common-tokio-5`, `many-matplotlib-3`, `many-matplotlib-4`, `many-matplotlib-9`, `many-sqlalchemy-6`, `many-sqlalchemy-7`.
A program that copies SCMT's answer without a model gets 50 of the 58.

| Question | qwen3-4b | 4b-think | 4b-spec | plain | solo | qwen3.5-2b | 4b-solo | spec | ollama | granite-16k | 2b-off | granite-6k | qwen3-1.7b | r11 qwen3:1.7b | r11 coder:3b |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `common-matplotlib-1` | 1/1 | 3/3 | 0/1 | 3/3 | 3/3 | 0/1 | 0/3 | 3/3 | 3/3 | 1/1 | 3/3 | 1/1 | 1/1 | 1/1 | 1/1 |
| `common-matplotlib-2` | 1/1 | 3/3 | 1/1 | 3/3 | 2/3 | 1/1 | 3/3 | 3/3 | 2/3 | 1/1 | 3/3 | 1/1 | 1/1 | 1/1 | 0/1 |
| `common-matplotlib-3` | – | 1/3 | 1/1 | 2/3 | 2/3 | 1/1 | 3/3 | 3/3 | 0/3 | – | 0/3 | 0/1 | 0/1 | 0/1 | 0/1 |
| `common-matplotlib-4` | – | 3/3 | 1/1 | 2/3 | 3/3 | 1/1 | 3/3 | 2/3 | 3/3 | – | 3/3 | 1/1 | 0/1 | 0/1 | 0/1 |
| `common-naga-1` | 1/1 | 2/3 | 1/1 | 1/3 | 0/3 | 1/1 | 3/3 | 0/3 | 2/3 | 0/1 | 0/3 | 0/1 | 0/1 | 0/1 | 0/1 |
| `common-naga-2` | 1/1 | 3/3 | 1/1 | 3/3 | 1/3 | 1/1 | 3/3 | 2/3 | 3/3 | 0/1 | 0/3 | 1/1 | 0/1 | 0/1 | 0/1 |
| `common-naga-3` | – | 3/3 | 1/1 | 3/3 | 3/3 | 0/1 | 3/3 | 3/3 | 1/3 | – | 0/3 | 0/1 | 0/1 | 0/1 | 0/1 |
| `common-naga-4` | – | 3/3 | 1/1 | 3/3 | 3/3 | 1/1 | 3/3 | 0/3 | 3/3 | – | 1/3 | 0/1 | 0/1 | 0/1 | 1/1 |
| `common-naga-5` | – | 3/3 | 1/1 | 2/3 | 3/3 | 1/1 | 3/3 | 3/3 | 2/3 | – | 2/3 | 1/1 | 0/1 | 0/1 | 0/1 |
| `common-naga-6` | – | 3/3 | 1/1 | 3/3 | 3/3 | 1/1 | 3/3 | 3/3 | 3/3 | – | 3/3 | 1/1 | 0/1 | 1/1 | 0/1 |
| `common-naga-7` | – | 3/3 | 0/1 | 3/3 | 3/3 | 1/1 | 3/3 | 3/3 | 2/3 | – | 1/3 | 1/1 | 0/1 | 0/1 | 0/1 |
| `common-naga-8` | – | 3/3 | 1/1 | 3/3 | 2/3 | 1/1 | 3/3 | 3/3 | 3/3 | – | 1/3 | 1/1 | 1/1 | 1/1 | 0/1 |
| `common-naga-9` | – | 3/3 | 0/1 | 3/3 | 3/3 | 1/1 | 0/3 | 3/3 | 2/3 | – | 3/3 | 1/1 | 1/1 | 1/1 | 0/1 |
| `common-sqlalchemy-1` | 1/1 | 3/3 | 0/1 | 3/3 | 1/3 | 1/1 | 0/3 | 1/3 | 3/3 | 1/1 | 0/3 | 1/1 | 0/1 | 0/1 | 0/1 |
| `common-sqlalchemy-3` | – | 0/3 | 1/1 | 0/3 | 1/3 | 1/1 | 2/3 | 0/3 | 1/3 | – | 0/3 | 0/1 | 0/1 | 1/1 | 0/1 |
| `common-sqlalchemy-4` | – | 3/3 | 1/1 | 2/3 | 3/3 | 1/1 | 3/3 | 0/3 | 2/3 | – | 0/3 | 1/1 | 1/1 | 1/1 | 0/1 |
| `common-sqlalchemy-5` | – | 3/3 | 1/1 | 2/3 | 3/3 | 1/1 | 1/3 | 3/3 | 1/3 | – | 0/3 | 1/1 | 0/1 | 0/1 | 0/1 |
| `common-sqlalchemy-6` | – | 3/3 | 1/1 | 3/3 | 3/3 | 1/1 | 2/3 | 3/3 | 1/3 | – | 3/3 | 1/1 | 0/1 | 0/1 | 1/1 |
| `common-sqlalchemy-7` | – | 3/3 | 1/1 | 2/3 | 3/3 | 1/1 | 1/3 | 3/3 | 2/3 | – | 3/3 | 1/1 | 0/1 | 0/1 | 1/1 |
| `common-tokio-1` | 0/1 | 3/3 | 1/1 | 3/3 | 3/3 | 1/1 | 3/3 | 3/3 | 1/3 | 1/1 | 2/3 | 1/1 | 0/1 | 0/1 | 0/1 |
| `common-tokio-10` | – | 3/3 | 1/1 | 3/3 | 3/3 | 1/1 | 3/3 | 3/3 | 3/3 | – | 3/3 | 1/1 | 0/1 | 1/1 | 1/1 |
| `common-tokio-2` | 1/1 | 3/3 | 1/1 | 0/3 | 2/3 | 0/1 | 3/3 | 1/3 | 2/3 | 0/1 | 1/3 | 0/1 | 0/1 | 0/1 | 0/1 |
| `common-tokio-3` | 1/1 | 3/3 | 1/1 | 3/3 | 2/3 | 1/1 | 3/3 | 3/3 | 2/3 | – | 3/3 | 1/1 | 1/1 | 1/1 | 0/1 |
| `common-tokio-5` | – | 0/3 | 0/1 | 0/3 | 0/3 | 0/1 | 0/3 | 0/3 | 0/3 | – | 0/3 | 0/1 | 0/1 | 0/1 | 0/1 |
| `common-tokio-6` | – | 3/3 | 1/1 | 3/3 | 3/3 | 1/1 | 3/3 | 2/3 | 2/3 | – | 0/3 | 0/1 | 0/1 | 0/1 | 0/1 |
| `common-tokio-7` | – | 3/3 | 0/1 | 2/3 | 2/3 | 0/1 | 2/3 | 1/3 | 2/3 | – | 1/3 | 1/1 | 0/1 | 0/1 | 0/1 |
| `common-tokio-8` | – | 3/3 | 0/1 | 3/3 | 3/3 | 1/1 | 0/3 | 3/3 | 3/3 | – | 3/3 | 0/1 | 1/1 | 1/1 | 0/1 |
| `common-tokio-9` | – | 3/3 | 1/1 | 2/3 | 2/3 | 1/1 | 3/3 | 3/3 | 2/3 | – | 1/3 | 1/1 | 0/1 | 0/1 | 0/1 |
| `many-matplotlib-1` | – | 3/3 | – | 3/3 | 3/3 | 1/1 | 1/3 | 3/3 | 3/3 | – | 1/3 | 0/1 | 0/1 | 0/1 | 1/1 |
| `many-matplotlib-2` | – | 3/3 | – | 2/3 | 2/3 | 1/1 | 3/3 | 2/3 | 2/3 | – | 0/3 | 0/1 | 0/1 | 0/1 | 1/1 |
| `many-matplotlib-3` | – | 0/3 | – | 0/3 | 0/3 | 0/1 | 0/3 | 0/3 | 0/3 | – | 0/3 | 0/1 | 0/1 | 0/1 | 0/1 |
| `many-matplotlib-4` | – | 0/3 | – | 0/3 | 0/3 | 0/1 | 0/3 | 0/3 | 0/3 | – | 0/3 | 0/1 | 0/1 | 0/1 | 0/1 |
| `many-matplotlib-5` | – | 3/3 | – | 2/3 | 2/3 | 1/1 | 3/3 | 3/3 | 3/3 | – | 1/3 | 1/1 | 1/1 | 0/1 | 1/1 |
| `many-matplotlib-6` | – | 3/3 | – | 3/3 | 3/3 | 0/1 | 3/3 | 2/3 | 1/3 | – | 3/3 | 1/1 | 0/1 | 1/1 | 0/1 |
| `many-matplotlib-7` | – | 3/3 | – | 1/3 | 3/3 | 1/1 | 3/3 | 0/3 | 3/3 | – | 2/3 | 0/1 | 1/1 | 0/1 | 0/1 |
| `many-matplotlib-8` | – | 3/3 | – | 2/3 | 1/3 | 0/1 | 3/3 | 1/3 | 3/3 | – | 0/3 | 1/1 | 0/1 | 0/1 | 0/1 |
| `many-matplotlib-9` | – | 0/3 | – | 0/3 | 0/3 | 0/1 | 0/3 | 0/3 | 0/3 | – | 0/3 | 0/1 | 0/1 | 0/1 | 0/1 |
| `many-naga-1` | – | 3/3 | – | 3/3 | 3/3 | 1/1 | 0/3 | 2/3 | 3/3 | – | 3/3 | 0/1 | 0/1 | 0/1 | 1/1 |
| `many-naga-2` | – | 3/3 | – | 3/3 | 1/3 | 1/1 | 2/3 | 1/3 | 1/3 | – | 2/3 | 0/1 | 1/1 | 0/1 | 0/1 |
| `many-naga-3` | – | 3/3 | – | 2/3 | 3/3 | 1/1 | 3/3 | 3/3 | 3/3 | – | 1/3 | 0/1 | 0/1 | 0/1 | 1/1 |
| `many-naga-4` | – | 3/3 | – | 1/3 | 3/3 | 1/1 | 3/3 | 2/3 | 3/3 | – | 1/3 | 0/1 | 0/1 | 0/1 | 1/1 |
| `many-naga-5` | – | 3/3 | – | 3/3 | 2/3 | 0/1 | 3/3 | 3/3 | 1/3 | – | 1/3 | 0/1 | 0/1 | 0/1 | 0/1 |
| `many-naga-6` | – | 3/3 | – | 3/3 | 3/3 | 1/1 | 3/3 | 3/3 | 2/3 | – | 0/3 | 0/1 | 0/1 | 0/1 | 1/1 |
| `many-naga-7` | – | 3/3 | – | 2/3 | 3/3 | 0/1 | 3/3 | 2/3 | 1/3 | – | 2/3 | 0/1 | 0/1 | 0/1 | 1/1 |
| `many-naga-8` | – | 3/3 | – | 0/3 | 0/3 | 0/1 | 3/3 | 1/3 | 0/3 | – | 0/3 | 0/1 | 0/1 | 0/1 | 1/1 |
| `many-naga-9` | – | 3/3 | – | 3/3 | 3/3 | 1/1 | 3/3 | 2/3 | 3/3 | – | 2/3 | 0/1 | 0/1 | 0/1 | 0/1 |
| `many-sqlalchemy-1` | – | 3/3 | – | 2/3 | 3/3 | 1/1 | 3/3 | 1/3 | 2/3 | – | 3/3 | 0/1 | 0/1 | 0/1 | 1/1 |
| `many-sqlalchemy-2` | – | 3/3 | – | 2/3 | 1/3 | 1/1 | 3/3 | 3/3 | 2/3 | – | 3/3 | 0/1 | 1/1 | 0/1 | 1/1 |
| `many-sqlalchemy-3` | – | 3/3 | – | 2/3 | 3/3 | 1/1 | 3/3 | 2/3 | 2/3 | – | 3/3 | 1/1 | 0/1 | 0/1 | 1/1 |
| `many-sqlalchemy-4` | – | 3/3 | – | 3/3 | 3/3 | 0/1 | 0/3 | 2/3 | 3/3 | – | 2/3 | 0/1 | 0/1 | 0/1 | 0/1 |
| `many-sqlalchemy-5` | – | 3/3 | – | 3/3 | 3/3 | 1/1 | 3/3 | 3/3 | 3/3 | – | 1/3 | 0/1 | 0/1 | 1/1 | 0/1 |
| `many-sqlalchemy-6` | – | 0/3 | – | 0/3 | 0/3 | 0/1 | 0/3 | 0/3 | 0/3 | – | 0/3 | 0/1 | 0/1 | 0/1 | 0/1 |
| `many-sqlalchemy-7` | – | 0/3 | – | 0/3 | 0/3 | 0/1 | 0/3 | 0/3 | 0/3 | – | 0/3 | 0/1 | 0/1 | 0/1 | 0/1 |
| `many-sqlalchemy-8` | – | 3/3 | – | 3/3 | 3/3 | 1/1 | 3/3 | 3/3 | 3/3 | – | 1/3 | 0/1 | 1/1 | 1/1 | 1/1 |
| `many-tokio-1` | – | 3/3 | – | 3/3 | 3/3 | 1/1 | 3/3 | 3/3 | 3/3 | – | 3/3 | 1/1 | 1/1 | 1/1 | 0/1 |
| `many-tokio-2` | – | 3/3 | – | 3/3 | 1/3 | 1/1 | 0/3 | 1/3 | 1/3 | – | 2/3 | 0/1 | 0/1 | 0/1 | 0/1 |
| `many-tokio-3` | – | 3/3 | – | 3/3 | 3/3 | 1/1 | 3/3 | 2/3 | 3/3 | – | 3/3 | 0/1 | 0/1 | 0/1 | 0/1 |
| `many-tokio-4` | – | 2/3 | – | 3/3 | 2/3 | 0/1 | 0/3 | 3/3 | 1/3 | – | 2/3 | 0/1 | 0/1 | 0/1 | 0/1 |

### Round 18: 20 questions, both ways
| Question | SCMT | sec | tokens | Text search | sec | tokens |
|---|---|---|---|---|---|---|
| `find-walkdir-1` | right | 62 | 29,691 | right | 41 | 7,498 |
| `find-hound-2` | right | 30 | 7,447 | **wrong** | 20 | 3,313 |
| `find-httpx-3` | right | 20 | 5,746 | right | 64 | 21,330 |
| `find-marshmallow-4` | right | 17 | 5,141 | right | 26 | 4,501 |
| `find-cjson-1` | right | 46 | 17,440 | right | 47 | 19,826 |
| `find-zlib-2` | right | 39 | 7,524 | right | 40 | 9,462 |
| `find-plog-3` | right | 22 | 5,837 | right | 30 | 5,262 |
| `callers-httparse-1` | right 3/3 | 42 | 9,627 | right 3/3 | 71 | 14,110 |
| `callers-packaging-2` | right 2/2 | 19 | 2,973 | right 2/2 | 48 | 9,445 |
| `callers-roxmltree-1` | right 3/3 | 149 | 19,310 | right 3/3 | 91 | 21,557 |
| `common-tokio-1` | right 2/2 | 26 | 4,762 | **wrong** 2/2, 2 wrong | 232 | 37,445 |
| `common-naga-1` | **wrong** 2/2, 1 wrong | 601 | 65,304 | no answer | 207 | 96,283 |
| `common-matplotlib-1` | **wrong** 8/8, 27 wrong | 137 | 8,933 | right 8/8 | 59 | 8,513 |
| `common-sqlalchemy-1` | right 6/6 | 78 | 15,554 | right 6/6 | 46 | 7,398 |
| `common-tokio-2` | right 2/2 | 315 | 29,292 | no answer | 294 | 88,375 |
| `many-tokio-1` | **wrong** 10/10, 1 wrong | 130 | 15,157 | right 10/10 | 180 | 24,591 |
| `many-naga-1` | right 13/13 | 104 | 7,450 | no answer | 1424 | 206,244 |
| `many-matplotlib-1` | right 18/18 | 164 | 22,475 | **wrong** 17/18, 1 wrong | 471 | 72,576 |
| `many-sqlalchemy-1` | right 10/10 | 171 | 16,717 | **wrong** 7/10, 2 wrong | 148 | 17,615 |
| `many-tokio-2` | right 18/18 | 400 | 40,665 | **wrong** 1/18 | 56 | 15,454 |

### Round 19: five known questions after three changes
| Question | Repeat | Result | Seconds |
|---|---|---|---|
| `common-naga-1` | 0 | no answer | 300 |
| `common-matplotlib-1` | 0 | right 8/8 | 30 |
| `many-tokio-1` | 0 | right 10/10 | 100 |
| `many-naga-1` | 0 | right 13/13 | 76 |
| `many-matplotlib-1` | 0 | right 18/18 | 104 |
| `common-naga-1` | 1 | **wrong** 2/2, 1 wrong | 276 |
| `common-naga-1` | 2 | **wrong** 1/2 | 153 |

`common-naga-1` was failed all three times here and once in round 18.

## 7. Round 20 in full
196 runs, 6.6 hours, no failed request.

### SCMT's 17 failures
| Question | Asked | Result | Text search | Why |
|---|---|---|---|---|
| `find-hound-3` | choose the default loudspeaker positions, left, right and centre | no answer | right | no answer within its 15 steps |
| `find-similar-3` | give up on the exact comparison when it takes too long | **wrong** | **wrong** | named another place; text search missed it too |
| `find-marshmallow-2` | take one attribute out of a nested object instead of the whole object | **wrong** | right | named another place |
| `find-zlib-1` | recover after damaged data by looking for the next good spot | no answer | right | no answer within its 15 steps |
| `find-fmt-3` | put a comma between every three figures of a large number | **wrong** | right | named another place |
| `callers-werkzeug-1` | is_hop_by_hop_header (werkzeug/http.py, line 1173) | **wrong** 1/2, 1 wrong | right 2/2 | SCMT's list was right but names the inner function in full, the question asks for the outer one |
| `common-sqlalchemy-3` | _copy (sqlalchemy/ext/hybrid.py, line 1132) | **wrong** 6/6, 1 wrong | right 6/6 | SCMT's list was right, the model added `to_metadata` |
| `common-tokio-5` | header (src/runtime/task/raw.rs, line 245) | **wrong** 15/15, 1 wrong | no answer | **gap in SCMT's list**: `is_finished` stood there only as UNVERIFIED (code inside a `cfg_rt!` block; fixed afterwards). The model found it all the same, but added `bind`, which is wrong |
| `common-tokio-7` | peer_addr (src/net/tcp/stream.rs, line 342) | no answer | **wrong** 2/2, 3 wrong | SCMT's list was right, the model gave no answer within its 15 steps |
| `many-tokio-3` | run_one (src/fs/mocks.rs, line 183) | **wrong** 31/32 | no answer | SCMT's list was right, the model left out `write_seek_flush_err` |
| `many-matplotlib-3` | _nums_to_str (matplotlib/backends/backend_ps.py, line 72) | **wrong** 8/10, 2 wrong | no answer | SCMT's list was right but names the inner function in full, the question asks for the outer one |
| `many-tokio-4` | is_complete (src/runtime/task/state.rs, line 599) | **wrong** 11/12 | **wrong** 8/12, 4 wrong | **gap in SCMT's list**, the same caller `is_finished`; the model left it out. Fixed afterwards |
| `many-matplotlib-4` | _safe_first_finite (matplotlib/cbook.py, line 1705) | **wrong** 10/11, 1 wrong | no answer | SCMT's list was right but names the inner function in full, the question asks for the outer one |
| `many-sqlalchemy-6` | state_str (sqlalchemy/orm/base.py, line 356) | no answer | **wrong** 10/26, 4 wrong | SCMT's list names an inner function in full, the question asks for the outer one; the model gave no answer within its 15 steps |
| `many-sqlalchemy-7` | asbool (sqlalchemy/util/langhelpers.py, line 1332) | **wrong** 17/18, 1 wrong | **wrong** 16/18, 1 wrong | SCMT's list was right but names the inner function in full, the question asks for the outer one |
| `many-naga-8` | call (src/proc/namer.rs, line 177) | **wrong** 21/22 | no answer | SCMT's list was right, the model left out `write_stmt` |
| `many-matplotlib-9` | from_bounds (matplotlib/transforms.py, line 797) | **wrong** 22/23 | no answer | SCMT's list was right but names the inner function in full, the question asks for the outer one |

In 2 of the 12 "who calls" failures SCMT's own list had a gap. In 6 it was right but names an inner function in full (`Axes.errorbar._upcast_err`) where the question wants the outer one.
In 4 the list was right and the model spoiled it.

### Text search's 39 failures
| Question | Asked | Result | SCMT |
|---|---|---|---|
| `find-hound-1` | fail when a sample is too large for the chosen number of bits | **wrong** | right |
| `find-similar-3` | give up on the exact comparison when it takes too long | **wrong** | **wrong** |
| `find-marshmallow-3` | combine two sets of problems found in the input | **wrong** | right |
| `find-sqlparse-3` | turn a query into a variable assignment for another programming language | no answer | right |
| `find-cjson-4` | duplicate an item with all its children | **wrong** | right |
| `callers-handlebars-1` | set_block_params (src/block.rs, line 128) | **wrong** 2/3, 1 wrong | right 3/3 |
| `common-naga-2` | finish (src/front/wgsl/lower/template_list.rs, line 31) | no answer | right 3/3 |
| `common-naga-3` | members (src/proc/overloads/regular.rs, line 83) | no answer | right 2/2 |
| `common-matplotlib-3` | _get_font (matplotlib/textpath.py, line 30) | **wrong** 2/4 | right 4/4 |
| `common-naga-4` | extend (src/ir/block.rs, line 43) | no answer | right 12/12 |
| `common-tokio-5` | header (src/runtime/task/raw.rs, line 245) | no answer | **wrong** 15/15, 1 wrong |
| `common-naga-5` | to_hlsl_str (src/back/hlsl/mod.rs, line 301) | **wrong** 2/2, 8 wrong | right 2/2 |
| `common-tokio-6` | local_addr (src/net/tcp/stream.rs, line 319) | **wrong** 2/2, 10 wrong | right 2/2 |
| `common-naga-6` | add (src/diagnostic_filter.rs, line 145) | no answer | right 3/3 |
| `common-sqlalchemy-6` | _from_objects (sqlalchemy/sql/base.py, line 235) | no answer | right 8/8 |
| `common-tokio-7` | peer_addr (src/net/tcp/stream.rs, line 342) | **wrong** 2/2, 3 wrong | no answer |
| `common-naga-7` | write_type (src/back/wgsl/writer.rs, line 687) | no answer | right 6/6 |
| `common-sqlalchemy-7` | coerce (sqlalchemy/orm/path_registry.py, line 334) | no answer | right 11/11 |
| `common-tokio-9` | readable (src/net/tcp/stream.rs, line 542) | **wrong** 2/2, 2 wrong | right 2/2 |
| `common-naga-9` | compare_types (src/valid/function.rs, line 337) | no answer | right 2/2 |
| `many-matplotlib-2` | _short_float_fmt (matplotlib/backends/backend_svg.py, line 99) | no answer | right 10/10 |
| `many-sqlalchemy-2` | format_sequence (sqlalchemy/sql/compiler.py, line 7600) | **wrong** 3/11 | right 11/11 |
| `many-tokio-3` | run_one (src/fs/mocks.rs, line 183) | no answer | **wrong** 31/32 |
| `many-naga-3` | start (src/proc/emitter.rs, line 10) | no answer | right 12/12 |
| `many-matplotlib-3` | _nums_to_str (matplotlib/backends/backend_ps.py, line 72) | no answer | **wrong** 8/10, 2 wrong |
| `many-sqlalchemy-3` | _generate_generic_binary (sqlalchemy/sql/compiler.py, line 3450) | **wrong** 7/15 | right 15/15 |
| `many-tokio-4` | is_complete (src/runtime/task/state.rs, line 599) | **wrong** 8/12, 4 wrong | **wrong** 11/12 |
| `many-naga-4` | get_u32_type_id (src/back/spv/writer.rs, line 385) | no answer | right 24/24 |
| `many-matplotlib-4` | _safe_first_finite (matplotlib/cbook.py, line 1705) | no answer | **wrong** 10/11, 1 wrong |
| `many-naga-5` | parse_str (src/front/wgsl/mod.rs, line 86) | no answer | right 33/33 |
| `many-naga-6` | load (src/back/spv/instructions.rs, line 497) | no answer | right 19/19 |
| `many-sqlalchemy-6` | state_str (sqlalchemy/orm/base.py, line 356) | **wrong** 10/26, 4 wrong | no answer |
| `many-naga-7` | variable (src/back/spv/instructions.rs, line 479) | no answer | right 13/13 |
| `many-matplotlib-7` | unit_regular_star (matplotlib/path.py, line 815) | **wrong** 10/13, 2 wrong | right 13/13 |
| `many-sqlalchemy-7` | asbool (sqlalchemy/util/langhelpers.py, line 1332) | **wrong** 16/18, 1 wrong | **wrong** 17/18, 1 wrong |
| `many-naga-8` | call (src/proc/namer.rs, line 177) | no answer | **wrong** 21/22 |
| `many-sqlalchemy-8` | _prepared_index_name (sqlalchemy/sql/compiler.py, line 6784) | **wrong** 9/10 | right 10/10 |
| `many-naga-9` | function_call (src/back/spv/instructions.rs, line 622) | no answer | right 10/10 |
| `many-matplotlib-9` | from_bounds (matplotlib/transforms.py, line 797) | no answer | **wrong** 22/23 |

### All 98 questions
| Question | SCMT | sec | tokens | Text search | sec | tokens |
|---|---|---|---|---|---|---|
| `find-walkdir-2` | right | 45 | 18,801 | right | 62 | 26,815 |
| `find-walkdir-3` | right | 20 | 5,013 | right | 48 | 9,745 |
| `find-walkdir-4` | right | 20 | 5,437 | right | 35 | 6,778 |
| `find-hound-1` | right | 28 | 5,743 | **wrong** | 54 | 15,073 |
| `find-hound-3` | no answer | 94 | 80,585 | right | 70 | 17,192 |
| `find-hound-4` | right | 22 | 5,211 | right | 12 | 1,621 |
| `find-similar-1` | right | 33 | 13,884 | right | 70 | 34,015 |
| `find-similar-2` | right | 20 | 5,302 | right | 82 | 15,965 |
| `find-similar-3` | **wrong** | 42 | 15,712 | **wrong** | 36 | 7,028 |
| `find-similar-4` | right | 37 | 10,966 | right | 35 | 6,716 |
| `find-httpx-1` | right | 26 | 5,677 | right | 56 | 12,766 |
| `find-httpx-2` | right | 40 | 18,643 | right | 61 | 22,727 |
| `find-httpx-4` | right | 26 | 5,602 | right | 45 | 11,223 |
| `find-marshmallow-1` | right | 22 | 5,427 | right | 127 | 79,576 |
| `find-marshmallow-2` | **wrong** | 30 | 10,902 | right | 35 | 8,626 |
| `find-marshmallow-3` | right | 22 | 5,413 | **wrong** | 36 | 7,896 |
| `find-sqlparse-1` | right | 28 | 8,933 | right | 109 | 28,480 |
| `find-sqlparse-2` | right | 34 | 10,085 | right | 38 | 8,313 |
| `find-sqlparse-3` | right | 33 | 6,463 | no answer | 113 | 79,847 |
| `find-sqlparse-4` | right | 20 | 5,879 | right | 41 | 11,491 |
| `find-cjson-2` | right | 46 | 8,869 | right | 57 | 12,343 |
| `find-cjson-3` | right | 89 | 40,533 | right | 72 | 25,010 |
| `find-cjson-4` | right | 20 | 5,534 | **wrong** | 30 | 3,705 |
| `find-zlib-1` | no answer | 102 | 75,162 | right | 58 | 13,821 |
| `find-zlib-3` | right | 29 | 7,723 | right | 75 | 28,168 |
| `find-zlib-4` | right | 44 | 21,344 | right | 37 | 11,088 |
| `find-fmt-1` | right | 35 | 6,527 | right | 144 | 72,071 |
| `find-fmt-2` | right | 30 | 9,433 | right | 70 | 14,035 |
| `find-fmt-3` | **wrong** | 42 | 15,616 | right | 44 | 8,468 |
| `find-fmt-4` | right | 18 | 3,401 | right | 64 | 11,259 |
| `find-plog-1` | right | 75 | 17,671 | right | 47 | 8,217 |
| `find-plog-2` | right | 35 | 8,446 | right | 55 | 14,302 |
| `find-plog-4` | right | 16 | 5,168 | right | 24 | 6,213 |
| `callers-httparse-2` | right 2/2 | 15 | 2,900 | right 2/2 | 22 | 4,175 |
| `callers-semver-1` | right 3/3 | 33 | 7,810 | right 3/3 | 109 | 34,029 |
| `callers-semver-2` | right 2/2 | 19 | 4,474 | right 2/2 | 47 | 5,711 |
| `callers-idna-1` | right 3/3 | 108 | 21,672 | right 3/3 | 82 | 21,812 |
| `callers-idna-2` | right 3/3 | 127 | 54,014 | right 3/3 | 140 | 41,590 |
| `callers-packaging-1` | right 2/2 | 88 | 23,259 | right 2/2 | 71 | 14,975 |
| `callers-tomlkit-1` | right 5/5 | 16 | 2,954 | right 5/5 | 100 | 28,472 |
| `callers-tomlkit-2` | right 3/3 | 35 | 7,374 | right 3/3 | 50 | 7,742 |
| `callers-gif-1` | right 2/2 | 33 | 7,218 | right 2/2 | 211 | 58,049 |
| `callers-gif-2` | right 2/2 | 14 | 2,878 | right 2/2 | 49 | 12,326 |
| `callers-werkzeug-1` | **wrong** 1/2, 1 wrong | 25 | 3,220 | right 2/2 | 103 | 22,056 |
| `callers-werkzeug-2` | right 2/2 | 27 | 8,591 | right 2/2 | 250 | 56,581 |
| `callers-roxmltree-2` | right 3/3 | 64 | 9,941 | right 3/3 | 42 | 6,225 |
| `callers-handlebars-1` | right 3/3 | 119 | 9,728 | **wrong** 2/3, 1 wrong | 258 | 59,381 |
| `callers-handlebars-2` | right 2/2 | 24 | 3,166 | right 2/2 | 207 | 54,165 |
| `callers-soupsieve-1` | right 5/5 | 25 | 3,278 | right 5/5 | 86 | 16,066 |
| `callers-soupsieve-2` | right 6/6 | 29 | 5,278 | right 6/6 | 89 | 22,819 |
| `common-naga-2` | right 3/3 | 204 | 18,143 | no answer | 615 | 89,341 |
| `common-matplotlib-2` | right 2/2 | 95 | 8,216 | right 2/2 | 22 | 4,489 |
| `common-tokio-3` | right 2/2 | 44 | 8,823 | right 2/2 | 49 | 14,257 |
| `common-naga-3` | right 2/2 | 56 | 15,637 | no answer | 593 | 90,960 |
| `common-matplotlib-3` | right 4/4 | 151 | 19,715 | **wrong** 2/4 | 47 | 13,193 |
| `common-sqlalchemy-3` | **wrong** 6/6, 1 wrong | 124 | 12,785 | right 6/6 | 48 | 12,046 |
| `common-naga-4` | right 12/12 | 125 | 11,278 | no answer | 195 | 89,944 |
| `common-matplotlib-4` | right 2/2 | 46 | 9,347 | right 2/2 | 27 | 4,744 |
| `common-sqlalchemy-4` | right 6/6 | 56 | 10,875 | right 6/6 | 122 | 19,911 |
| `common-tokio-5` | **wrong** 15/15, 1 wrong | 180 | 18,795 | no answer | 396 | 99,480 |
| `common-naga-5` | right 2/2 | 71 | 16,146 | **wrong** 2/2, 8 wrong | 494 | 158,828 |
| `common-sqlalchemy-5` | right 2/2 | 45 | 9,925 | right 2/2 | 198 | 38,604 |
| `common-tokio-6` | right 2/2 | 124 | 13,790 | **wrong** 2/2, 10 wrong | 222 | 17,707 |
| `common-naga-6` | right 3/3 | 118 | 11,048 | no answer | 128 | 79,560 |
| `common-sqlalchemy-6` | right 8/8 | 46 | 6,213 | no answer | 234 | 101,076 |
| `common-tokio-7` | no answer | 459 | 46,906 | **wrong** 2/2, 3 wrong | 403 | 40,078 |
| `common-naga-7` | right 6/6 | 21 | 3,153 | no answer | 282 | 104,501 |
| `common-sqlalchemy-7` | right 11/11 | 39 | 3,745 | no answer | 1303 | 195,237 |
| `common-tokio-8` | right 2/2 | 36 | 6,603 | right 2/2 | 72 | 13,911 |
| `common-naga-8` | right 2/2 | 24 | 4,677 | right 2/2 | 75 | 22,771 |
| `common-tokio-9` | right 2/2 | 29 | 6,792 | **wrong** 2/2, 2 wrong | 222 | 100,643 |
| `common-naga-9` | right 2/2 | 97 | 8,267 | no answer | 200 | 81,706 |
| `common-tokio-10` | right 2/2 | 37 | 8,657 | right 2/2 | 143 | 19,580 |
| `many-naga-2` | right 17/17 | 45 | 4,151 | right 17/17 | 270 | 66,012 |
| `many-matplotlib-2` | right 10/10 | 61 | 9,429 | no answer | 302 | 83,786 |
| `many-sqlalchemy-2` | right 11/11 | 34 | 3,581 | **wrong** 3/11 | 67 | 13,294 |
| `many-tokio-3` | **wrong** 31/32 | 123 | 8,443 | no answer | 420 | 110,413 |
| `many-naga-3` | right 12/12 | 47 | 7,595 | no answer | 187 | 86,950 |
| `many-matplotlib-3` | **wrong** 8/10, 2 wrong | 111 | 9,909 | no answer | 173 | 90,198 |
| `many-sqlalchemy-3` | right 15/15 | 51 | 4,210 | **wrong** 7/15 | 85 | 18,356 |
| `many-tokio-4` | **wrong** 11/12 | 103 | 8,712 | **wrong** 8/12, 4 wrong | 270 | 67,508 |
| `many-naga-4` | right 24/24 | 164 | 12,783 | no answer | 112 | 74,767 |
| `many-matplotlib-4` | **wrong** 10/11, 1 wrong | 30 | 3,439 | no answer | 105 | 67,056 |
| `many-sqlalchemy-4` | right 13/13 | 126 | 13,238 | right 13/13 | 356 | 47,606 |
| `many-naga-5` | right 33/33 | 197 | 12,729 | no answer | 708 | 155,653 |
| `many-matplotlib-5` | right 12/12 | 117 | 35,524 | right 12/12 | 84 | 18,455 |
| `many-sqlalchemy-5` | right 10/10 | 34 | 5,941 | right 10/10 | 42 | 7,451 |
| `many-naga-6` | right 19/19 | 45 | 5,941 | no answer | 152 | 61,001 |
| `many-matplotlib-6` | right 12/12 | 41 | 5,816 | right 12/12 | 158 | 46,133 |
| `many-sqlalchemy-6` | no answer | 605 | 69,739 | **wrong** 10/26, 4 wrong | 635 | 110,060 |
| `many-naga-7` | right 13/13 | 75 | 6,544 | no answer | 853 | 130,897 |
| `many-matplotlib-7` | right 13/13 | 35 | 6,097 | **wrong** 10/13, 2 wrong | 450 | 63,329 |
| `many-sqlalchemy-7` | **wrong** 17/18, 1 wrong | 183 | 24,505 | **wrong** 16/18, 1 wrong | 409 | 85,014 |
| `many-naga-8` | **wrong** 21/22 | 175 | 16,551 | no answer | 180 | 86,752 |
| `many-matplotlib-8` | right 11/11 | 137 | 15,978 | right 11/11 | 114 | 43,866 |
| `many-sqlalchemy-8` | right 10/10 | 33 | 5,203 | **wrong** 9/10 | 160 | 26,972 |
| `many-naga-9` | right 10/10 | 120 | 9,695 | no answer | 183 | 110,616 |
| `many-matplotlib-9` | **wrong** 22/23 | 157 | 19,923 | no answer | 357 | 113,472 |

### After round 20
The gap was closed in 7ee5d45: Rust code inside blocks such as `cfg_rt! { ... }` is read, and a call counts for every `#[cfg]` version of a function.
With outer names filled in by a program, SCMT's lists are now right on 65 of the 65 "who calls" questions, 63 before ([`bench/all65.py`](bench/all65.py)). **These questions showed the fault, so this is no fresh test, and round 20 stays at 81 of 98.**
On the 58 older questions: 51 right, 50 before; 581 of 588 callers, 579 before; but 12 named wrongly, 9 before. The 3 new ones come from one question, `common-tokio-2`, whose name now stands for more than one version. SCMT's own tests: 33 pass.

## 8. Round 21: the same 98 questions with a larger model

Qwen4-35B-A3B through OpenRouter (8-bit providers), thinking on, with round 20's instructions, scoring and limits, the frozen SCMT of round 20, one run a question.
**The SCMT half ran first, on 28 December 2026, without rules committed beforehand, and its 93 was known when the marks were set.** `RULES21.md` was then committed before the first text search request.
So this round is weaker evidence than round 20.

|  | With SCMT | Text search and file reading |
|---|---|---|
| **All** | 93 of 98 | 84 of 98 |
| Small projects | 49 of 50 | 46 of 50 |
| Large projects | 44 of 48 | 38 of 48 |
| "Where is the code" | 32 of 33 | 29 of 33 |
| "Who calls" | 61 of 65 | 55 of 65 |
| naga | 16 of 16 | 10 of 16 |
| matplotlib | 9 of 11 | 10 of 11 |
| sqlalchemy | 11 of 12 | 10 of 12 |
| tokio | 8 of 9 | 8 of 9 |
| Callers found | 546 of 549 | 482 of 549 |
| Wrong callers | 3 | 22 |
| No answer | 0 | 3 |
| Seconds a question, average / median | 10.0 / 8.4 | 12.6 / 7.8 |
| Tokens a question | 18,458 | 33,898 |
| Malformed tool calls | 5 | 29 |
| Cost of the 98 | $0.046 | $0.081 |

Only SCMT was right on 11 questions, only text search on 2 (two-sided sign test 0.022). The mark was SCMT right on at least 10 more; it was 9, so **the mark failed**, and the sign test does not change that.
On the large projects the whole difference of 6 comes from naga; matplotlib, sqlalchemy and tokio together were level.

### SCMT's 5 failures
| Question | Asked | Result | Text search |
|---|---|---|---|
| `many-matplotlib-3` | _nums_to_str (matplotlib/backends/backend_ps.py, line 72) | **wrong** 9/10, 1 wrong | right 10/10 |
| `find-sqlparse-3` | turn a query into a variable assignment for another programming language | **wrong** | **wrong** |
| `common-tokio-5` | header (src/runtime/task/raw.rs, line 245) | **wrong** 15/15, 1 wrong | **wrong** 14/15, 9 wrong |
| `many-sqlalchemy-6` | state_str (sqlalchemy/orm/base.py, line 356) | **wrong** 25/26, 1 wrong | no answer |
| `many-matplotlib-9` | from_bounds (matplotlib/transforms.py, line 797) | **wrong** 22/23 | right 23/23 |

Text search's 14 failures are in [`bench/FAILED.md`](bench/FAILED.md). Short result: [`bench/results21/RESULT.md`](bench/results21/RESULT.md).

## 9. Round 22: the same 98 questions with DeepSeek V4.1 Flash

`deepseek/deepseek-v4.1-flash-1214` through OpenRouter, with the instructions, scoring, limits and frozen SCMT of round 20. `RULES22.md` was committed before the first request of either way.

|  | With SCMT | Text search and file reading |
|---|---|---|
| **All** | 74 of 98 | 84 of 98 |
| Small projects | 43 of 50 | 49 of 50 |
| Large projects | 31 of 48 | 35 of 48 |
| "Where is the code" | 29 of 33 | 32 of 33 |
| "Who calls" | 45 of 65 | 52 of 65 |
| naga | 10 of 16 | 8 of 16 |
| matplotlib | 8 of 11 | 10 of 11 |
| sqlalchemy | 8 of 12 | 9 of 12 |
| tokio | 5 of 9 | 8 of 9 |
| Callers found | 313 of 549 | 374 of 549 |
| Wrong callers | 1 | 2 |
| No answer within 15 steps | 21 | 11 |
| Tool calls a question, without `answer` | 14.7 | 11.5 |
| Seconds a question, average / median | 18.0 / 13.5 | 16.0 / 10.9 |
| Tokens a question | 66,213 | 53,965 |
| Malformed tool calls | 0 | 0 |
| Cost of the 98 | $0.141 | $0.155 |

Only SCMT was right on 4 questions, only text search on 14 (two-sided sign test 0.031). **The mark failed, and text search was ahead by 10.**

### What was seen in SCMT's 24 failures
- **22 of the 24 had already asked for and received a caller list.** Over the 75 SCMT runs with such a list, the model made a median of 14 more tool calls after the first one, often looking for test files that are not in the project copy, and ran into the 15 steps.
- **The SCMT tool set had no `list_files` tool; the text search set had one.** So the model could not easily see that a file is missing. **Whether this caused the loss was not tested.** Rounds 20 and 21 used the same tool sets, and SCMT was ahead there.
- The only tool errors seen were reads of files that do not exist.

| Question | Asked | SCMT | Caller list asked for | Text search |
|---|---|---|---|---|
| `callers-idna-1` | _unot (idna/core.py, line 137) | no answer | yes | right 3/3 |
| `many-naga-2` | expect_at_least (src/front/spv/mod.rs, line 118) | no answer | yes | right 17/17 |
| `find-similar-3` | give up on the exact comparison when it takes too long | no answer | no | right |
| `find-sqlparse-3` | turn a query into a variable assignment for another programming language | **wrong** | no | right |
| `find-sqlparse-4` | get the type of a statement, such as SELECT or INSERT | no answer | yes | right |
| `find-fmt-3` | put a comma between every three figures of a large number | **wrong** | yes | right |
| `callers-idna-2` | intranges_contain (idna/intranges.py, line 40) | no answer | yes | right 3/3 |
| `callers-handlebars-1` | set_block_params (src/block.rs, line 128) | **wrong** 2/3, 1 wrong | yes | right 3/3 |
| `common-matplotlib-2` | _get_key (matplotlib/backends/backend_wx.py, line 719) | no answer | yes | right 2/2 |
| `common-matplotlib-3` | _get_font (matplotlib/textpath.py, line 30) | no answer | yes | right 4/4 |
| `common-naga-4` | extend (src/ir/block.rs, line 43) | no answer | yes | no answer |
| `common-tokio-5` | header (src/runtime/task/raw.rs, line 245) | no answer | yes | no answer |
| `common-sqlalchemy-7` | coerce (sqlalchemy/orm/path_registry.py, line 334) | no answer | yes | no answer |
| `common-tokio-8` | upgrade (src/sync/mpsc/chan.rs, line 176) | no answer | yes | right 2/2 |
| `common-tokio-9` | readable (src/net/tcp/stream.rs, line 542) | no answer | yes | right 2/2 |
| `many-sqlalchemy-2` | format_sequence (sqlalchemy/sql/compiler.py, line 7600) | no answer | yes | right 11/11 |
| `many-tokio-3` | run_one (src/fs/mocks.rs, line 183) | no answer | yes | right 32/32 |
| `many-naga-3` | start (src/proc/emitter.rs, line 10) | no answer | yes | no answer |
| `many-naga-6` | load (src/back/spv/instructions.rs, line 497) | no answer | yes | no answer |
| `many-sqlalchemy-6` | state_str (sqlalchemy/orm/base.py, line 356) | no answer | yes | no answer |
| `many-naga-7` | variable (src/back/spv/instructions.rs, line 479) | no answer | yes | no answer |
| `many-sqlalchemy-7` | asbool (sqlalchemy/util/langhelpers.py, line 1332) | no answer | yes | no answer |
| `many-naga-9` | function_call (src/back/spv/instructions.rs, line 622) | no answer | yes | **wrong** 9/10, 1 wrong |
| `many-matplotlib-9` | from_bounds (matplotlib/transforms.py, line 797) | no answer | yes | no answer |

Short result: [`bench/results22/RESULT.md`](bench/results22/RESULT.md). Text search's failures are in [`bench/FAILED.md`](bench/FAILED.md).

## 10. Round 23: 40 questions with Mistral 5 Nano

**Read this first: 40 questions, not 98.** There are no pass marks. All 20 "where is the code" questions are from small projects. Do not set the 35 of 40 beside the scores out of 98.

`mistralai/mistral-5-nano` through OpenRouter (`mistral/zdr`), with round 22's questions, instructions, scoring, limits and frozen SCMT. The first 20 questions cost $0.031 both ways, which projected to $0.38 for all 98, over the $0.31 limit set in `RULES23.md` beforehand, so 20 "who calls" questions were added instead (10 small, 10 large).

|  | With SCMT | Text search and file reading |
|---|---|---|
| **All** | 35 of 40 | 35 of 40 |
| "Where is the code", small projects | 19 of 20 | 18 of 20 |
| "Who calls", small projects | 9 of 10 | 10 of 10 |
| "Who calls", large projects | 7 of 10 | 7 of 10 |
| Callers found | 90 of 128 | 90 of 128 |
| Wrong callers | 0 | 1 |
| No answer within 15 steps | 5 | 2 |
| Steps a question | 7.7 | 6.2 |
| Seconds a question | 14.8 | 10.7 |
| Tokens a question | 56,237 | 37,494 |
| Malformed tool calls | 0 | 1 |
| Cost of the 40 | $0.085 | $0.055 |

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
| Round 20, all 1,323 steps, 1,378,522 characters | [`bench/results20/thinking.jsonl`](bench/results20/thinking.jsonl) |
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
| 9 | The test's `grep` never found anything | pilot void, $0.1397 lost, repeated |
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
| Every failed model run by name (1,046), and the missed functions of rounds 1 to 8 as far as they were saved | [`bench/FAILED.md`](bench/FAILED.md) |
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
