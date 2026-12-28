# SCMT: plan for the next improvements (2026-12-25)

Status: rounds 5, 6 and 7 are done. Round 7 is merged and installed. **C++ failed its marks on new projects for the third time, so
C++ tuning stops; clangd is the answer for C++.** Results: `REPORT.md`. Next, if wanted: the 30B test below.

Rules for every step: work on a new branch, fix the pass marks before writing code (`bench/RULES7.md` for the next round), run held-out tests once, and
report a failed mark as failed. The three STM32 projects and the 18 document questions of round 4 are used up, so new ones are needed.

## Done: round 7, calls hidden inside C and C++ macros
Status: done, all four new projects failed at least one of the marks 1 to 3. The text below is the plan as it was.

**Problem:** this is the largest cause of silent misses left (round 6, `REPORT.md`). SCMT names a macro as the caller and leaves the rest to
the reader. Looked up in round 6's used-up projects:

| gap | example | today's answer |
|---|---|---|
| A. The function's name is handed to a macro as an argument | benchmark: `CHECK_COUNTER_VALUE` passes `GetCounterAs` on to another macro | "0 callers", no warning, but 19 functions call it |
| B. The list stops at the macro | re2: `LogMessage::stream` is called through `LOG` and `CHECK`, and `CHECK` again through `CHECK_EQ`, `ASSERT_NE`, ... | names `LOG` and `CHECK`, not the functions that use them |
| C. The macro's own warning is not passed on | re2: the answer for `CHECK` starts with INCOMPLETE, the one for `stream` does not | looks complete, misses 21 callers |

**What to do**, in this order, the cheapest gain in trust first:
1. C: if a macro in the chain has an INCOMPLETE answer, the function's answer says INCOMPLETE too.
2. A: a project function's name inside a macro body as an argument of another macro counts as a possible call: a warning, or a caller
   where the inner macro clearly calls it.
3. B: follow macros to the functions that use them, and list those as `through LOG`. Keep the answer short: at most the usual
   number of places, then a count.

**Pass marks**, to be fixed in `bench/RULES7.md` before any code:
- New C++ projects, each by itself: found at least 95 %, wrong at most 2 %, silently incomplete at most 3 % (the same as round 6).
- Needless warnings and answer length get a limit too, because steps 1 to 3 could pass by warning about everything.
- C (STM32), Rust, Python and the ESP32 libraries not worse than now.

**Needs:** three or four new C++ projects (small downloads, the owner's OK first). The ones of rounds 5 and 6 become development projects.
**Key:** g++ merges `always_inline` functions into their callers, which made 384 of benchmark's 707 misses false. Decide in the rules, before
any score, how the key treats them.
**Risk:** two rounds of C++ work did well on known projects and failed on new ones. If round 7 fails its marks as well, stop tuning C++ and
point to clangd for it.

## NOW: round 8, a better search model (done 2026-12-25: marks 2 and 9 of 9 failed, no gain in right answers, 33 % smaller; merged for size and speed only, at the owner's decision; see REPORT.md)

**Problem:** `search` uses potion-base-8M, a general English model from 2024. MinishLab has published newer models of the same kind (MIT licence).
SCMT already combines the model with keyword search (BM25), so the gain may be small. Old questions: 33 of 36 right for code, 14 of 18 for documents.

| Candidate | Weights | Program, estimated |
|---|---|---|
| A. potion-base-8M (now) | 30.2 MB | 41 MB (measured) |
| B. blink-8M-int8 | 7.7 MB | about 18 MB |
| C. blink-code-16M-int8 | 16.0 MB | about 27 MB |
| D. C for code, B for documents | 23.7 MB | about 35 MB |

Not tested: shimmer (sparse, needs other search code, overlaps with BM25) and the full-size versions (4 times bigger).

### Part 1, on the first "go"
1. Branch `round8`. Commit `bench/RULES8.md` before any code: the marks below, tolerance, measuring method.
2. Download `model.safetensors` and `tokenizer.json` of B and C from `huggingface.co/minishlab`, at a fixed revision. Record the SHA-256 hashes.
   The files are never edited.
3. Loader in `src/search.rs`: read number type and size from the file header, accept F32 and I8, stop with a clear message on anything else.
   No new dependency in SCMT. A must give the same answers as before, byte for byte.
4. Compatibility check: a separate program in `bench/` uses `model2vec-rs` on the same files. On plain lower-case words without punctuation the
   two vectors must have a cosine of at least 0.9999. For code they differ on purpose: SCMT splits names and drops punctuation first.
5. Run A to D on the old questions: 24 + 12 for code, 18 for documents. Keyword and model weights stay 0.5 / 0.5 for all.
6. Report the table, name the choice, **stop**.

Measured for each candidate, same PC, same projects, release build:
- code score and document score, separately: right place in the first 3, and in the first 500 tokens
- program size in bytes
- peak RAM of one search (`/usr/bin/time -v`)
- time of one search: 20 runs after one warm-up, median and slowest, on a small and a large project; as a command and through the running server

**Choice:** most right answers, code and documents together, with neither lower than A. If equal, the smallest program. The old questions are used up:
they choose a candidate, they prove nothing. If none qualifies, round 8 ends here.

### Part 2, only on a second "go"
Freeze the choice in a commit. New projects, not opened before, named in an amendment to `RULES8.md` before download: at least 40 code questions
(Rust, Python, C, C++) and 20 document questions, written and committed before any search is run. Old and new each run once.

Marks:
1. code questions right in the first 3: not fewer than old.
2. document questions right in the first 3: not fewer than old.
3. better in one way: at least 3 more right in total, or a program at least 20 % smaller.
4. program not bigger than old.
5. peak RAM at most 1.1 times old.
6. median search time at most 1.2 times old.
7. mean answer length at most 1.1 times old.
8. `callers`, `callees`, `impact`, `path`, `outline`, `show`: byte for byte the same as old.
9. `cargo test --release` passes, and a running server answers like a fresh one after random edits (`again.py`).

A failed mark is reported as failed; the questions are not changed afterwards. With 60 questions, a difference of one or two means nothing.
Merge and install only when the owner says so, with the previous binary kept as `bench/work/bin/old8`.

## DONE (rounds 9 and 10): test with a 30B model
Result in REPORT.md. The comparison with text search is not valid: the test's `grep` was faulty. Open: the text runs again, only on the owner's go.
See "Also open" below. It answers the bigger question, whether SCMT helps an offline model at all. It could also come first, since the
Rust, Python and C lists are already good. Only after a cost estimate and the owner's go.

---
# Done: the six steps of round 5

## 1. Use the build settings (C/C++)
**Problem:** SCMT reads every `#if` branch, because it does not know which one is compiled. All 22 wrong callers of round 4 come from
the preprocessor.

1. Find the settings: `compile_commands.json` if there is one, otherwise CubeIDE's generated `subdir.mk`, otherwise `.cproject`.
   ESP-IDF and PlatformIO can generate `compile_commands.json`.
2. Collect the macros: start from the `-D` options and follow each file's `#include` lines in order, recording `#define` and `#undef`.
   Vendor headers are read for macros only.
3. Judge every `#if`: active, not active, or unknown. Unknown keeps today's behaviour; SCMT never guesses.
4. Use the result: inactive calls go in a separate "not in your build" list, never silently dropped. A macro with several definitions
   uses the active one, and a macro that replaces a function of the same name is named instead of the function.

Needs no compiler. Mainly new code next to `src/c.rs`.
**To decide:** which configuration to use when a project has several (Debug and Release).

## 2. Shorten document answers
**Problem:** failed mark of round 4: 638 tokens instead of 265 in folders with documents only (limit: 1.3 times).

Today up to 20 places are shown, each with a preview. Keep the full preview for the first 3, and only the heading and line for the next
few. The order stays the same, so the top-3 score cannot change.

## 3. Follow calls over several levels
The call graph is already in memory, so this is a walk through it.

- `scmt impact NAME`: callers of callers, grouped by level, with a depth limit. "What could break if I change this?"
- `scmt path A B`: one chain from A to B. For interrupts it starts from every `*_IRQHandler`. "Can this run inside an interrupt?"

Callbacks passed as pointers break the chain, so the answer must say where it may be incomplete.

## 4. Measure C++ and ESP32
**Problem:** both were only tried by hand; there is no score.

- The method used for C (`-fcallgraph-info`) does not work with the installed ESP32 compiler
  (PlatformIO `toolchain-xtensa-esp32`): it does not know the option.
- C++: use a newer compiler, such as the one in CubeIDE, on C++ code that it can build.
- ESP32: compile without optimisation and read the calls from the machine code with `objdump`. Not tried yet.

## 5. Known Rust and Python misses
**Problem:** in round 3, 9 of 2,412 answers silently missed 20 callers. 11 of those callers belong to one function, `read_be` in png
(`buf.read_be()?`), where the type of `buf` is not worked out.

Find out why, then fix it or at least show a warning. Proving it needs new projects. Small gain.

## 6. Speed on very large projects
**Problem:** 1.46 million lines of Rust take 20 s, and any changed file makes SCMT read everything again.

Keep the parsed files in memory and re-read only the changed ones. This helps inside Claude Code; single commands would also need a cache
on disk. Can wait: normal projects take about a second.

## 7. HTML headings in documents (done: merged and installed; numbers at the end of REPORT.md)
**Problem:** SCMT splits Markdown only at `#` and underlined headings. A file that writes its headings as HTML, such as ripgrep's `FAQ.md`
(`<h3 name="order">`), is not split at its questions; both versions missed the same 4 questions about it in round 8.

Split at `<h1>` to `<h6>` as well, not inside code blocks, with the heading text without tags, also when the text is on the next lines.
Done when a unit test covers both forms, and files without HTML headings give the same answers as before. The round 8 questions are used up:
they may show that it works, they prove nothing.

## 8. `outline` in folders with only documents (done: merged and installed; numbers at the end of REPORT.md)
**Problem:** `outline` promises the headings of a file, but in a folder that holds only documents it answers "No Rust, Python, C or C++ files
here: SCMT cannot answer this." As soon as one code file is there, it works.

Let `outline` answer for documents there too; commands that need code keep the message.
Done when a unit test covers a folder with only documents, and all answers in folders with code stay the same.

## Done in rounds 9 and 10: test with a 30B model
Give the model the same code questions with SCMT and with plain text search; compare correct answers and tokens used. Costs OpenRouter
credit, so only after a cost estimate and the owner's go-ahead.

## Not now
More languages, or a search model that makes the program bigger (round 8 tests smaller ones). Trustworthy answers in the languages already covered matter more.
