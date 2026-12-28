# SCMT: benchmark report

## Where things stand (after round 11, 2026-12-25)

**Rust, Python and C caller lists are close to complete. C++ lists are not, and failed their marks twice.** Rounds 1 to 8 are merged and installed.

Latest result on projects that were not used while building:

| | found | wrong | silently incomplete | from |
|---|---|---|---|---|
| C, four STM32 projects | 99.7 to 100 % | 0 to 1.08 % | 0 | rounds 4 and 5 |
| Rust and Python, eight projects | 98.8 % | 1.43 % | 0.41 % | round 5 |
| C++, four ESP32 Arduino libraries | 98.9 to 100 % | 0 to 4.13 % | 0 to 1.15 % | round 5 |
| C++, four other projects | **50.4 to 99.8 %** | 0.38 to **3.39 %** | 1.12 to **5.08 %** | round 6 |

| round | about | outcome |
|---|---|---|
| 1 | against codegraph and ripwire | pass |
| 2 | a warning when a list may be incomplete | better, three marks failed |
| 3 | `read::<T>()` | no gain on new projects, two marks failed |
| 4 | C, and document search | C passes, one mark failed (length of document answers, cured in round 5) |
| 5 | build settings, `impact`, `path`, speed, C++ key | 17 of 19 marks pass; C++ and ESP32 fail |
| 6 | C++ test macros and unknown types | development marks pass; on new projects one of four passes |
| 7 | calls hidden inside C++ macros | none of four new projects passes marks 1 to 3; C++ tuning stopped |
| 8 | a smaller search model | no gain in right answers, program 33 % smaller; **two of nine marks failed**; merged for size and speed only |
| 9 | offline models, small projects | pilot only: 10 of 10 with and without SCMT, questions too easy |
| 10 | offline models, large projects, hard caller questions | mark of +10 points failed for both models; **the comparison is not valid: the test's `grep` was faulty** (see the round) |
| 11 | two tiny local models (2 and 3 billion parameters) | **not useful**: 1 and 2 of 20 right alone, 24 and 31 % with SCMT's answer handed over; copying that answer without a model gives 86 % |

Open: calls inside C++ macros (`LOG`, `CHECK`), the largest cause of silent misses left.
The sections below are kept as they were written, so the older ones describe older versions.

## Round 1: SCMT against codegraph and ripwire (2026-12-24)

SCMT (smart code mapping tool, command `scmt`) was called `codemap` until 2026-12-24. The frozen rules and the raw results keep the old name.

**Verdict: scmt passes the mark that was fixed before it was written.** Clearly ahead on callers and on short
answers; level with ripwire on search when long answers are allowed. It covers only Rust, Python and Markdown.

Held-out test: 6 projects and one document set that were not used while building, run once, nothing changed afterwards.
Raw output: `bench/RESULTS-heldout.txt`. Rules: `bench/RULES.md`.

| | scmt | codegraph 1.6.7 | ripwire 0.7.3 |
|---|---|---|---|
| Real callers found | **97.5 %** | 89.3 % | 90.8 % |
| Listed callers that are wrong | **under 0.1 %** | 2.5 % | 10.1 % |
| Functions with callers where it shows none | **15** | 39 | 32 |
| Search, right place in the first 500 tokens (34 questions) | **29** | 10 | 18 |
| Search, right place in the first 2500 tokens | 29 | 15 | 28 |
| Mean search answer, tokens | **556** | 3070 | 2829 |
| Tool descriptions a model must carry, tokens | about 400 (5 tools) | about 500 (1 tool) | about 10,600 (33 tools) |
| Size on disk | 35 MB | 300 MB | 64 MB |
| After an edit | correct at once | needs `sync` | correct at once |

| Pass mark | Result |
|---|---|
| 1. Callers within 1 point of codegraph or better | pass (+8.2 points found, 2.5 points fewer wrong) |
| 2. Search at least level with ripwire at 2500 tokens | pass, by one question: treat it as a tie |
| 3. Tool descriptions below 1000 tokens | pass |

## Where scmt loses or is weak
- **Languages.** No C, C++, TypeScript or anything else. ripwire and codegraph read many. For C firmware use one of them.
- **Incomplete lists without a warning.** `elf` `parse_at`: 20 of 23 callers missing and nothing says so (the calls come
  through macros and generics). About 50 of the 69 missed pairs had no warning. The "silent" score does not show this,
  because it only counts functions whose callers are all missing. An empty or short list is still not proof.
- **Code search with long answers:** 23 of 24, ripwire 24 of 24.
- **Documents:** 6 of 10 (ripwire 4). Four of ten questions missed is not good.
- **fancy-regex:** codegraph found 99.6 %, scmt 99.2 %. **jinja2 and markdown:** ripwire found slightly more
  (98.5 and 98.2 % against 98.3 and 96.9 %), with many more wrong ones.
- **Very large projects:** `stm32-metapac` (7.9 million generated lines) needs more than 4 GB and fails under that limit;
  scipy takes 14 s, sympy 17 s. codegraph keeps an index, so later questions there are quick.

## How far to trust this
- I wrote the tool, the questions and the scoring. Freezing them first and holding projects back limits the bias, it does
  not remove it.
- The caller keys come from rust-analyzer and Pyright, so they carry those programs' mistakes.
- codegraph was scored on the links in its database, so any warning in its text answers is not counted.
- 34 search questions are few: a difference of one or two means nothing.
- **Not tested:** a real 30B model using it, and whether it makes Claude Code faster or better on real tasks.

## Robustness
Run over about 2,190 other libraries on this PC: one failure (`stm32-metapac`, memory). An earlier version used 12 GB on
scipy, the PC ran out of memory and the Claude app was closed. Fixed; scipy now takes 0.9 GB, and test runs have a hard limit.

## Speed (this PC)
Small projects 0.05 to 0.2 s per question. As a running tool server on program01: first question 0.6 s, then 4 to 50 ms.

## Recommendation
- **Claude Code on the PC:** scmt for Rust and Python; codegraph or ripwire only for other languages.
- **Offline 30B model:** scmt. Five simple tools and answers of about 550 tokens leave most of its context free. Try it
  with the real model before relying on it.

## Next, if wanted
1. Warn when a function is also used inside macros or generics that scmt cannot follow. Needs new held-out projects.
2. C support, the biggest gap for firmware.
3. Before publishing anything: check the licence of the word model in `models/`.

## Round 2: can a `callers` list be trusted? (2026-12-24)
Rules and pass marks were fixed first (`bench/RULES2.md`). Seven projects not used before, run once: ttf-parser, quick-xml, gif,
textwrap, werkzeug, serial, mako. 3,190 answers, 3,739 required callers. Raw output: `bench/results2/`.

| | old | new | mark | result |
|---|---|---|---|---|
| found | 98.2 % | 98.5 % | not lower | pass |
| wrong | 1.10 % (49) | 1.09 % (49) | < 0.5 % | **fail** |
| silent misses | 35 | 23 | at most a third of old | **fail** |
| needless warnings | 12.8 % | 15.3 % | at most 15 % | **fail** |
| average answer | 53 tokens | 62 tokens (1.17x) | at most 1.3x | pass |
| places in a warning | - | at most 8 | 8 | pass |

- The wrong callers did not increase. 26 of the 31 answers containing them are in serial, which has one implementation per
  operating system; the answer key follows only one platform. This may explain most of them, but it was not checked case by case.
- 12 of the 18 answers with a silent miss are in ttf-parser (for example `kern.rs is_variable`, `index.rs to_u32`). Cause not traced yet.
- quick-xml's key is thin: 440 required callers, 2,797 call sites the language server could not resolve. Those sites count neither way.
- The scorer was corrected before this run to credit the old version for callers it shows as "mentioned".
- These projects have now been read: a further fix needs new ones.

## Round 3: the fix for `read::<T>()`, on eight new projects (2026-12-24)
Rules fixed first (`bench/RULES3.md`), run once: roxmltree, plist, handlebars, png, bs4, pexpect, soupsieve, watchdog.
2,412 answers, 3,579 required callers. Raw output: `bench/results3/`.

| | old | new | mark | result |
|---|---|---|---|---|
| found | 97.8 % | 97.8 % | at least 98 %, not lower | **fail** |
| wrong | 0.69 % (25) | 0.69 % (25) | < 0.5 % | **fail** |
| answers silently missing a caller | 9 (0.37 %) | 9 (0.37 %) | at most 1 %, not more | pass |
| needless warnings | 8.6 % | 8.6 % | at most 15 % | pass |
| average answer | 50 tokens | 50 tokens | at most 1.3x | pass |
| places in a warning | at most 8 | at most 8 | 8 | pass |

- The fix changed no score here: old and new gave the same result on every project, so this round does not show that it helps in
  general. On the round 2 projects, now development projects, silent misses fell from 23 to 7 and found rose from 98.5 to 99.6 %.
- 20 callers were missed silently, in 9 answers. 11 of them are one function, `read_be` in png (`buf.read_be()?`).
  Other cases: handlebars `call`, plist `custom`, bs4 `setup`. Not fixed; a fix needs new projects again.
- The other-system rule changed nothing in this batch: no caller was moved out of "wrong" by it, so the strict number is also 0.69 %.
- Some callers counted as wrong are real when read by hand, for example pexpect `run_command` -> `repl_run_command_async`
  (`replwrap.py:92`). They still count as wrong. The rest were not all checked.

Round 2 follow-up, serial: all 26 answers with "wrong" callers come from code that picks its implementation at run time by system
(`serial/__init__.py`, `tools/list_ports.py`, `tools/list_ports_posix.py`). They are valid callers on some system. serial is Python,
so its key is from Pyright. Built as Windows and macOS, Pyright confirms 17 of the 42 callers; the rest are .NET, Java and
`comports` cases, judged by reading the code. SCMT was not tuned for them.

## Round 4: C/C++ and document search (2026-12-25)
Rules fixed first (`bench/RULES4.md`); held-out runs done once with commit f155edf. Raw output: `bench/results4/`.

| | mark | old | new | result |
|---|---|---|---|---|
| 1. right document section in the first 3 (18 new questions) | more than old, at least 13 | 11 | 14 | pass |
| 2. `program02` questions (seen before, no proof) | above 6 of 10 | 6 | 8 | pass |
| 3. code search questions (24 + 12) | no fewer | 33 | 33 | pass |
| 4. mean answer, the 18 new questions | at most 1.3x old | 265 tokens | 638 tokens (2.4x) | **fail** |
| 4. mean answer, the older questions | at most 1.3x old | 587 | 592 (1.01x) | pass |
| 8. Rust and Python callers unchanged | no difference in 2,312 answers | | none | pass |

C, against gcc's own call graph, vendor code included:

| project | found (5: at least 95 %) | wrong (6: below 1 %) | silently missing (7: at most 1 %) |
|---|---|---|---|
| program03 | 2011 of 2011 | 22 of 2045 = **1.08 %** | 0 of 1611 |
| program04 | 634 of 634 | 0 of 634 | 0 of 689 |
| program05 | 366 of 367 | 0 of 366 | 0 of 450 |
| together | 99.97 %, pass | 0.72 %, pass | 0 of 2750, pass |

- Mark 6 did not say whether it is judged per project or together. Together it passes; program03 alone is over it.
- All 22 wrong callers come from the preprocessor. 15 go through debug trace macros that have a real and an empty definition; this
  build takes the empty one. 4 stand in the argument of `assert_param`, which this build empties. 3 are functions that a macro of the
  same name replaces (`#define HAL_IPCC_TX_IRQHandler(...) HW_IPCC_Tx_Handler()`): SCMT then names the function although the macro
  runs, whatever the build. Not fixed: a fix needs new projects to prove it.
- Mark 4 fails because in a folder with documents only, documents may now fill the whole answer (before: a few places).
- The one missed call (`HAL_UART_Transmit` from `__io_putchar`) was in an answer marked INCOMPLETE. One file of that project
  (`main.c`, missing header `bmp280.h`) does not compile and is left out of the key.
- The key holds direct calls in one build configuration. Calls through function pointers are in neither.
- **C++ and ESP32 have no key.** They were tried by hand on copies of an ESP32-S3 AMOLED demo and the Arduino-ESP32 libraries and core.
  These trials led to fixes (globals of the same name in different sketches, overloads told apart by number of arguments).
- With `--vendor`, that demo (408 MB of C, 94 % of it picture and font data, LVGL four times) first used over 7 GB of memory. Rows of
  plain numbers are now skipped: 0.9 GB, 9 s. Without `--vendor` it takes about 1 s.

## Round 5: the six steps of plan.md (2026-12-25)
Rules fixed first (`bench/RULES5.md`); code frozen at commit 5f3b94e; held-out runs done once. Raw output: `bench/results5/`.
"Old" is the installed version. **17 of 19 marks pass. The C++ mark (11) and the ESP32 mark (12) fail.**

| step | mark | old | new | result |
|---|---|---|---|---|
| 1. build settings | 1. callers found, new STM32 project (program06) | 445 of 445 | 445 of 445 | pass |
| | 2. wrong callers there | 0 | 0 | pass |
| | 3. silently missing there | 0 of 455 | 0 of 455 | pass |
| | 4. the 22 wrong callers of round 4 (at least 15 gone) | 22 | 3 left | pass |
| | 5. same answers without build files (455 questions) | | 0 differ, but see below | pass |
| 2. documents | 6. mean answer, at most 345 tokens | 638 | 214 | pass |
| | 7. first 3 places the same (28 questions) | | 28 of 28 | pass |
| | 8. search ranking score not lower | 0.35 | 0.35 | pass |
| 3. several levels | 9. `impact`: at least 97 % or a warning | | 633 of 633 (431 questions) | pass |
| | 10. `path`: 200 random pairs agree | | 200 of 200, but see below | pass |
| 4. C++ and ESP32 | 11. C++ | | see the next table | **fail** |
| | 12. ESP32 | | see the next table | **fail** |
| 5. Rust and Python | 13. silently incomplete, at most 1 % | 13 of 965 | 4 of 965 = 0.41 % | pass |
| | 14. found; wrong | 95.4 %; 1.48 % | 98.8 %; 1.43 % | pass |
| | 15. `read_be` in png lists its 11 callers | no | yes | pass |
| 6. speed | 16. same answer as a fresh start after an edit | | 3,750 answers, 0 differ | pass |
| | 17. second answer at most half the time of the first | | 2.8 s after 6.4 to 6.7 s (42 to 44 %) | pass |
| always | 18. `cargo test --release` | | 22 passed | pass |
| | 19. other Rust and Python answers unchanged | | only step 5's own changes | pass |

C++ and ESP32, new version (old in brackets). Marks: found at least 95 %, wrong at most 2 %, silently incomplete at most 3 %.

| project | found | wrong | silently incomplete |
|---|---|---|---|
| jsoncpp | **91.0 %** (83.7) | **2.63 %** (0.45) | **5.88 %** (7.61) |
| yaml-cpp | **56.1 %** (48.4) | 0.09 % (0.48) | 2.85 % (3.02) |
| leveldb | **81.8 %** (63.1) | 0.40 % (1.60) | **5.57 %** (5.67) |
| ESP32 WiFi | 98.9 % (same) | **4.13 %** = 9 of 218 (same) | 1.15 % (same) |
| ESP32 Update | 32 of 32 | 0 | 0 |
| ESP32 Preferences | 14 of 14 | 0 | 0 |
| ESP32 HTTPClient | 61 of 61 | 1 of 64 = 1.56 % | 0 |

- **C++ answers cannot be trusted as complete, least of all for code used by tests.** 1,986 of the 2,254 missed callers (88 %) stand in the
  body of a test macro such as `TEST_F(BloomTest, Small) { ... }`. SCMT does not see such a body as part of the test class. Example: a
  test in jsoncpp calls `checkMemberCount`, and SCMT answers "0 callers" without a warning.
- The two development projects reached 99.8 % and 98.3 %, far above the held-out ones: the C++ work fitted those two too closely.
- jsoncpp got worse on wrong callers. 27 of the 32 are `c_str()` calls credited to the one function of that name in the project.
- ESP32 WiFi: 8 of the 9 wrong callers are calls in the arguments of log macros (`log_e(...)`) that the build empties. Step 1 should
  cure this where there are build settings (not tested on ESP32); an Arduino library folder has none.
- **Step 1 shows no gain on the new STM32 project**, because the old version made no mistake there. The gain (22 wrong callers to 3) is
  on the project it was built with.
- Mark 5: a first check found 35 answers with other text. The only difference is the reworded closing note about `#if` branches; the
  comparison was then repeated without that note.
- Mark 10 is weak: none of the 200 random pairs has a chain, so it only shows that `path` invents none. A second set, 200 pairs that do
  have a chain, was added: all 200 agree.
- Mark 17 compares with the new version's own first answer. As a single command, the same folder takes 7.3 s (old: 8.4 s) and 1.56 GB
  of memory (old: 1.50 GB). An unchanged folder takes 0.2 s inside the MCP server.
- Still silently missed in step 5: three `match_*_vectored` functions in httparse (1 caller each) and `_state` in tomlkit (7).

How the answer keys were made, all decided before scoring:
- C++: g++ 15 call graph. Left out because they did not compile: `util/api.cpp` (yaml-cpp); `db_bench_tree_db`, `db_test` and
  `env_windows` (leveldb). `tests/test_header_only*` of pugixml was left out too. The gtest bundled with yaml-cpp was moved to an include path.
- A C++ question about `f` counts every function whose full name ends in `f`.
- Rust: build scripts and procedural macros were switched off, so no downloaded Rust or Python code ran. Two settings that httparse's
  build script would make were given by hand. packaging also has keys for Windows and macOS.

Downloaded: 13 archives, 3.7 MB together (limit 1 GB), source code only, nothing installed. They are in `bench/work/r5/dl`, and
`SIZES.txt` there has the full addresses. Size in bytes:

| source | projects |
|---|---|
| GitHub | tinyxml2 10.0.0 (642,421), pugixml 1.14 (576,683), jsoncpp 1.9.6 (212,682), yaml-cpp 0.8.0 (1,017,151), leveldb 1.23 (242,925) |
| crates.io | semver 1.0.28 (33,064), hex 0.4.3 (13,299), httparse 1.10.1 (45,190), fastrand 2.5.0 (20,782) |
| PyPI | idna 3.22 (227,462), packaging 26.4 (355,877), tomlkit 0.15.3 (204,435), tabulate 0.10.0 (91,754) |

Next, if wanted: read test macro bodies as part of their test class, or at least warn; and do not credit `x.c_str()` to a project
function when the type of `x` is unknown. This round's held-out projects are now used up, so proof needs new ones.

## Round 6: C++ test macros and calls on unknown types (2026-12-25)

Rules: `bench/RULES6.md`, fixed before any code. Old = 2449574, new = 0d0956f (frozen before the downloads). Raw output: `bench/results6`.
**Marks 1 to 3 fail: of four new projects only SQLiteCpp passes all.** C++ caller lists still cannot be trusted on new code.

What changed: test macro bodies (`TEST_F`, `TEST_P`, `TYPED_TEST`, `TEST_CASE_METHOD`, `BENCHMARK_F`) count as part of their test class;
standard library method names on an unknown type give a warning, not a guessed caller; `x.as<T>()` is read; namespaces decide between
functions of one name; annotation macros such as `GUARDED_BY(x)` no longer break the parsing; `it->f()` on an unknown iterator gives a warning.

Held out, one run, old → new:

| project | found (≥95 %) | wrong (≤2 %) | silently incomplete (≤3 %) | marks 1, 2, 3, 4 |
|---|---|---|---|---|
| re2 2022-06-01 | 93.10 → 93.03 % | 1.53 → 1.53 % | 3.77 → 3.60 % | fail, pass, fail, pass |
| SQLiteCpp 3.3.1 | 99.61 → 99.81 % | 0.38 → 0.38 % | 2.25 → 1.12 % | pass, pass, pass, pass |
| cxxopts 3.1.1 | 87.69 → 87.77 % | 4.38 → 3.39 % | 1.50 → 1.16 % | fail, fail, pass, pass |
| benchmark 1.8.3 | 48.18 → 50.42 % | 1.56 → 1.36 % | 5.89 → 5.08 % | fail, pass, fail, pass |

Development, old → new (these projects were tuned on, so the numbers say little about new code):

| project | found | wrong | silently incomplete |
|---|---|---|---|
| jsoncpp | 91.00 → 98.89 % | 2.63 → 0.08 % | 5.88 → 1.04 % |
| yaml-cpp | 56.13 → 98.29 % | 0.09 → 0.03 % | 2.85 → 1.07 % |
| leveldb | 81.81 → 98.75 % | 0.40 → 0.15 % | 5.57 → 0.41 % |

Marks 5 to 9 pass: `checkMemberCount` lists its caller; tinyxml2, pugixml, the five ESP32 libraries and six STM32 projects are not worse;
Rust and Python answers are the same; 23 unit tests pass.

Looked up after the run, so not part of the result:
- **The gain is small because the new projects fail for other reasons.** The round 5 causes that were cured are rare in them.
- re2: `LogMessage::stream` behind the `LOG(...)` macros (21 missed callers, no warning) and calls inside test macros. The new version lost
  two callers of `IndexValue::value` (`i->value()` on an iterator), which now give a warning.
- cxxopts: mostly the inside of its bundled Catch header, reached through `CHECK(...)` (warned), and `result["x"].as<T>()` (no warning).
- benchmark: calls at file level through `BENCHMARK(f)->Arg(8)`, calls inside `BM_CHECK` and `CHECK_COUNTER_VALUE`.
- **A weakness of the key:** g++ merges `always_inline` functions into their callers even at `-O0`. In benchmark, 384 of the 707 missed callers are of
  this kind (`State::skipped`, `StartKeepRunning`, `FinishKeepRunning`), and SCMT's answer is the right one. Without them found is about 69 %
  (719 of 1042), still a fail. The key was not changed.

Key: 151 files, 4 did not compile and were left out: `fuzz.cpp` (cxxopts); the Python binding, `gnu_posix_regex.cpp`, `cxx03_test.cc`
(benchmark). SQLiteCpp and cxxopts needed `-include cstdint` for g++ 15. Include paths were adjusted before any score was taken.

Downloaded with the owner's OK: 4 archives, 3.4 MB (`bench/results6/downloads.txt`), compiled only, nothing installed or run. They are now used up.
Next, if wanted: follow calls through nested macros (`LOG`, `CHECK`) or at least warn, since that is the largest silent cause left.

## Round 7: calls hidden inside C++ macros (2026-12-25)

Rules: `bench/RULES7.md`, fixed before any code. Old = 05a3b29, new = c2d676f (frozen before the downloads). Raw output: `bench/results7`.
**None of the four new projects passes marks 1 to 3, so C++ tuning stops here, as decided in `plan.md`.** For complete C++ lists, use clangd.

What changed: `callers` also lists the functions that reach a function through macros (`276 more through CHECK, LOG and ...`, at most 40
names, then a count); an uncertain use of such a macro makes the answer INCOMPLETE; functions handed to a macro, names glued with `##` and
file-level chains such as `BENCHMARK(f)->Arg(8)` are followed. Also two fixes that have nothing to do with macros: `p[i].f()`, and calls
from a nested class to the class around it.

Held out, one run, old → new:

| project | found (≥95 %) | wrong (≤2 %) | silently incomplete (≤3 %) | named in the answer itself | failed marks |
|---|---|---|---|---|---|
| snappy 1.1.10 | 80.13 → 80.13 % | 0.39 → 0.39 % | 1.83 → 1.83 % | 78.85 → 80.13 % | 1 |
| double-conversion 3.3.0 | 98.33 → 98.33 % | 8.26 → 8.26 % | 0.65 → 0.65 % | 83.42 → 91.76 % | 2, 6 |
| CLI11 2.3.2 | 95.69 → 96.01 % | 0.35 → 0.35 % | 3.31 → 3.50 % | 94.48 → 96.01 % | 3 |
| spdlog 1.9.2 | 77.23 → 77.23 % | 4.75 → 4.75 % | 0.92 → 0.92 % | 77.17 → 77.23 % | 1, 2 |

Marks 4, 5 and 7 (not worse than old, needless warnings, length) pass on all four. The same marks fail with the scoring as first written.
**The gain on new projects is small:** the callers behind macros are now named in one answer, but hardly any new caller is found, and
CLI11 has one silent miss more (`Option::results`).

Development, old → new (tuned on, so the numbers say little about new code):

| project | found | wrong | silently incomplete | named in the answer itself |
|---|---|---|---|---|
| benchmark | 74.27 → 86.28 % | 1.07 → 1.02 % | 3.12 → 1.75 % | 58.60 → 78.90 % |
| re2 | 93.06 → 94.30 % | 1.53 → 1.51 % | 3.51 → 0.35 % | 83.62 → 86.16 % |
| cxxopts | 87.77 → 89.14 % | 3.39 → 3.34 % | 1.16 → 0.17 % | 75.14 → 89.14 % |
| yaml-cpp | 98.31 → 99.38 % | 0.03 → 0.78 % | 1.07 → 0 % | 98.31 → 99.38 % |

- Mark 8 passes. With the scoring as first written it fails: benchmark's silent misses go from 4.09 to 8.58 %, because that scoring never
  counts callers outside functions, which SCMT now names more often.
- **Mark 9 fails:** wrong callers in yaml-cpp (mostly calls that are in the source, but that g++ drops because their `if` is always
  false), and mark 6 on pugixml, jsoncpp, re2 and benchmark, at least partly because of the limit of 40 names.
- Mark 10 passes: five STM32 projects score the same as before. Marks 11 to 13 pass: Rust and Python answers are the same; 24 unit tests
  pass; 600 answers after random edits equal those of a fresh start.

Looked up after the run, so not part of the result:
- double-conversion: all 85 wrong callers belong to `CheckHelper`. A test header defines `DOUBLE_CONVERSION_ASSERT` as `CHECK` under
  `#ifdef DEBUG`, and SCMT follows it into the library, where another definition holds. SCMT does mark that macro "only if DEBUG is defined".
- snappy: `RefillTag` is called through `MAYBE_REFILL`, a macro inside a function, and SCMT says "0 callers" without a warning. Most other
  misses give a warning, such as `ReadTestDataFile`, which has two definitions.
- spdlog: a large part is its bundled copy of the fmt library, which is mostly templates. It was not moved out, because the rules only
  name test frameworks.

Key: 126 files; one did not compile and was left out (`WindowsTest.cpp`, CLI11). Prepared before any score: `catch.hpp` moved out of spdlog
(CLI11's is a 9-line wrapper of its own and stayed); snappy's two generated headers written by hand from their templates, without the
optional compression libraries and CPU extensions; spdlog built as a compiled library. Commands: `bench/held7.sh`.

Downloaded with the owner's OK: 4 archives, 8.8 MB (`bench/results7/downloads.txt`), compiled only, nothing installed or run. They are now used up.

## Round 8: a smaller search model (2026-12-25)

Rules: `bench/RULES8.md`. Old = 3ad1b4a (potion-base-8M), new = 36d9dea (blink-code-16M-int8), frozen before the downloads. Raw output:
`bench/results8`. **Marks 2 and 9 failed.** On new projects the new model finds as much as the old one, not more: the 6 extra right
answers on the old questions (33 to 39 of 54) did not come back.
**Decision (the owner, 2026-12-25): merged into `main` for its size and speed only. The two failed marks stand.** Previous binary:
`bench/work/bin/old8`.

75 new questions on 10 projects and 5 documents (`bench/questions8.py`), committed before the first search; each version run once.

| mark | old | new | |
|---|---|---|---|
| 1. code, first 3, of 50 | 30 | 31 | pass |
| 2. documents, first 3, of 25 | 17 | 16 | **fail** |
| 3. 3 more right in total, or 20 % smaller | 47 | 47, 33 % smaller | pass, by size only |
| 4. program, bytes | 40,939,912 | 27,594,376 | pass |
| 5. peak RAM, small / large project | 45.3 / 146.6 MB | 42.0 / 141.0 MB | pass |
| 6. median time, server small / large | 24 / 337 ms | 9 / 241 ms | pass |
| 6. median time, command small / large | 141 / 1275 ms | 161 / 1219 ms | pass (worst 1.14 times) |
| 7. mean answer length, tokens | 460 | 456 | pass |
| 8. other commands, 15,570 answers | | 0 different | pass |
| 9. tests; server after edits, 3000 answers | | 26 tests pass; 1 answer different | **fail** |

Decides nothing: 1/rank code 0.527 to 0.539, documents 0.551 to 0.602; right within 500 tokens, code 39 and 39, documents 19 and 18; first 3
by language Rust 11 and 11 of 15, Python 9 and 10 of 15, C 6 and 6 of 10, C++ 4 and 4 of 10. Questions that avoid the words of the wanted
name: 11 and 12 of 30; that may use them: 19 and 19 of 20. The writer of the questions is a model that may remember these projects.

Mark 9: the order of two almost equal results changed. The old version fails the same test too (1 of 500 answers on cJSON, another query).
Probable cause, not proven by a fix: the keyword score adds numbers in the random order of a `HashMap` (`src/search.rs`, `rank`), so the last
digits vary. The same query asked 25 times gives 6 different outputs with the old version and 5 with the new one.
Also seen: `RG_FAQ.md` writes its headings as HTML (`<h3>`), SCMT does not split there, and both versions miss the same 4 questions about it.

### After round 8: search answers in a fixed order (2026-12-25, merged and installed)
The cause was the one suspected above. The keyword score is now added up in alphabetical order of the words (`BTreeMap` instead of `HashMap`).
- New unit test: fails on the old code, passes with the fix. `cargo test --release`: 27 pass.
- The test of mark 9 again, same edits: 3000 answers compared, **0 different** (`bench/results9/edits.txt`).
- Stricter, because one difference in 3000 can also stay away by chance: 425 questions, each asked of 10 fresh servers. Before the fix 3 had
  more than one answer, now 0, and no answer that the old code never gave (`bench/stable9.py`, `bench/results9/stable.txt`).
- The 75 questions of round 8: still 31 of 50 for code and 16 of 25 for documents.

This does not change the result of round 8: mark 9 failed for the version that was tested.

### After round 8: documents split at HTML headings (2026-12-25, merged and installed)
`<h1>` to `<h6>` at the start of a line now begin a section, not inside code blocks, also when the text is on the next lines (up to 10).
- New unit test for both forms. `cargo test --release`: 28 pass.
- Files without HTML headings: 591 Markdown files from the cargo registry, **0** outlines differ (`bench/headings10.py`); the 28 older document
  questions (`bench/docsame.py`) give the same first 3 places.
- Files with an HTML heading: 27 of 48 outlines changed. In the other 21 the tag is inside a code block (20) or holds only a picture (1).
- The 25 document questions of round 8 are used up and prove nothing; they show a mixed picture (`bench/faq10.py`). Of the 4 questions missed
  in `RG_FAQ.md`, 3 are now found, at places 1, 6 and 9, and 1 is still missed. Two others move down, from 3 to 4 and from 3 to 5, as more
  sections now compete. Right in the first 3: **16 before, 15 after**. Nothing was tuned on this.

### After round 8: `outline` in folders with only documents (2026-12-25, merged and installed)
`outline` now lists the headings there. `callers`, `callees`, `show`, `impact` and `path` keep the message that there is no code, and so does
`outline` in a folder without any readable file.
- New unit test, which failed before the change. `cargo test --release`: 29 pass.
- Folders with code: 11 projects (the 10 of round 8 and SCMT itself), 11,789 answers to every command except `search`, **0** different from the
  installed version (`bench/other8.py`). `search` does not pass through the changed line.

## Round 9: offline models on small projects, pilot only (2026-12-25)
Rules: `bench/RULES9.md`. `qwen/qwen4-35b-a3b` and `meta/muse-glimmer-1.5` through OpenRouter, each with SCMT or with plain text search.
The first pilot was void (`grep` never found anything, my mistake). In the second, both models got 10 of 10 both ways. SCMT used 1.07 times
(Qwen4) and 0.84 times (Glimmer) the tokens of text search. So on small projects no gain was seen. The full test was not run. Cost $0.20.

## Round 10: offline models on large projects (2026-12-25)
> **Correction (2026-12-25, found after the test): the comparison with text search is not valid as it stands.** The `grep` tool of the test
> script answered "nothing found" whenever a model filtered by a path (`src/net/tcp/stream.rs`) instead of a plain file name, also when the
> text was there. This hit text search only: 303 searches in 105 of 174 runs with Qwen4, 70 searches in 32 of 174 runs with Glimmer. Those runs
> took more steps and tokens, and 18 of Qwen4's 24 and 5 of Glimmer's 6 wrong text answers are among them. In the pairs without the fault SCMT used
> 0.78 (Qwen4, 69 pairs) and 0.63 times (Glimmer, 142 pairs) the tokens, with +7.3 and +0.7 points right answers; those are probably the easier
> questions, so this is no fair result either. **Do not quote "less than half the tokens" or the gain in right answers.** The numbers of the SCMT runs
> themselves (96.0 % and 100 % right) are not affected. A fair number needs the text runs again with a repaired `grep`.

Rules: `bench/RULES10.md`. 60 questions "which functions call this one directly" on tokio, naga, matplotlib and sqlalchemy (105,000 to 231,000
lines), both ways, 3 repeats, 720 runs, $2.76. **The questions were chosen to be hard for text search**, so this holds for large projects and
caller questions only, not for code questions in general.

Two questions had a wrong key, found because all 12 runs of each gave the same extra callers, and confirmed in the source: `common-tokio-4`
(calls inside a macro block) and `common-sqlalchemy-2` (a call under an import alias). They are dropped for both ways, as the rules say.

| 58 questions x 3 | Qwen4, scmt | Qwen4, text | Glimmer, scmt | Glimmer, text |
|---|---|---|---|---|
| exactly right | 167/174 (96.0 %) | 150/174 (86.2 %) | 174/174 (100 %) | 168/174 (96.6 %) |
| callers found | 1748/1764 | 1572/1764 | 1764/1764 | 1747/1764 |
| wrong callers | 15 | 26 | 0 | 3 |
| runs without an answer | 0 | 10 | 0 | 1 |
| tokens a run | 35,805 | 79,977 | 30,741 | 65,820 |
| cost a run | $0.00075 | $0.00113 | $0.00482 | $0.00863 |

| mark | Qwen4 | Glimmer |
|---|---|---|
| 1. right answers at least +10 points | **+9.8, fail** | **+3.4, fail** |
| 2. tokens at most 0.7 times | 0.45, pass | 0.47, pass |
| 3. neither kind more than 5 points worse | +7.1, pass | +3.3, pass |

With all 60 questions mark 1 is +9.4 and +3.3: the same outcome. "SCMT helps this model on large projects" needed all three marks, so it is
**not shown for either model** by the rules set beforehand. The token saving measured here is withdrawn too: the `grep` was faulty (see the correction above).
Glimmer got 96.6 % with text search, so +10 was out of its reach.

Limits: the 3 repeats of a question are not independent, so these are 58 questions, not 174. For names used more than once, and for Rust, the
keys had only a rough check against the source. "Where is the code" questions were not asked on large projects.

## Round 11: two tiny models on this PC (2026-12-25)
Full report: `TEST-REPORT-LOCAL.md`. Rules: `bench/RULES11.md`. `qwen3:1.7b` and `qwen2.5-coder:3b` failed the mark for useful (80 %).
Alone: 1 and 2 of 20 right with SCMT, 0 with text search. With SCMT's answer handed over: 14 and 18 of 58; a program copying that answer: 50 of 58.
The text side of the handed-over part (0 of 58) is no fair comparison: `grep` lines show only 16 of the 588 callers.
