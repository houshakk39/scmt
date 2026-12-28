# Round 7: calls hidden inside C and C++ macros. Fixed before any code was written (2026-12-25)

Old = commit 05a3b29 (binary `bench/work/bin/new6`, the installed one). New = the finished version, frozen in a commit before the held-out
runs. Each held-out run happens once. A failed mark is reported as failed. A project whose key cannot be built is dropped and named.

Key: `cppkey.py` with one change, decided before any score: `-Dalways_inline=noinline`, because g++ merges `always_inline` functions into
their callers even at `-O0` and then blames SCMT for the right answer. The keys of all C++ projects are built again this way; old and new
are both scored against the new keys.
Score: found, wrong and silently incomplete as in rounds 5 and 6 (the scorer follows a macro in the list by asking for its callers). Added:
- needless warnings: answers with a warning although no caller is missing, in % of the answers.
- in the answer itself: the wanted callers that the one answer names, without asking again about a macro.
- mean length of the text answer in characters.

Development (their code may be read): tinyxml2, pugixml, jsoncpp, yaml-cpp, leveldb, re2, SQLiteCpp, cxxopts, benchmark; ESP32 WebServer,
WiFi, Update, Preferences, HTTPClient.
Held out, chosen by name and macro style, code not opened: snappy 1.1.10 (gtest, own CHECK macros), double-conversion 3.3.0 (own test macros),
CLI11 2.3.2 (Catch), spdlog 1.9.2 (SPDLOG_ macros, Catch). Downloaded only after the owner's OK. A bundled copy of a test framework
(`catch.hpp`, gtest) is moved out of the project first: Catch was read during development, and it is library code. Headers that a build
system would generate are written by hand from their template. All this before any score.

Held out, each project by itself:
1. found at least 95 %.
2. wrong at most 2 %.
3. silently incomplete at most 3 %.
4. found not lower and wrong not higher than old by more than 0.1 points.
5. needless warnings at most 3 points above old.
6. in the answer itself: at most 2 points below found.
7. mean length at most 1.3 times old.

Development:
8. re2, cxxopts, benchmark: silently incomplete at most 3 %. `LogMessage::stream` (re2) names functions that use `LOG`;
   `Results::GetCounterAs` (benchmark) names its callers or starts with INCOMPLETE.
9. every development project: found not lower, wrong and silently incomplete not higher than old by more than 0.1 points; marks 5 to 7 hold.
10. the STM32 projects of rounds 4 and 5: found, wrong and silently missing not worse than old.

Always:
11. Rust and Python answers byte for byte the same as old. 12. `cargo test --release` passes. 13. a running server answers like a fresh one
after random edits (`again.py`).

If marks 1 to 3 fail again on most held-out projects: stop tuning C++ and point to clangd for it (decided in `plan.md`).

## Amendment, 2026-12-25, before any change to `src/` and before a held-out project was downloaded

The scorer could never count one kind of right answer: for `int dummy = AddContextCases();` SCMT says "line 60, top level of the file", and
g++ books the call under a start-up function that it makes at the end of the file. The same for a macro on file level that makes a function
(`BENCHMARK_MAIN()`). Now a caller "top level of the file" counts when its line is where the start-up function makes the call, or where the
made function begins. Old and new are scored alike. The scoring as first written stays as `--strict`; the report gives both, and says so if
a mark holds in only one of them.
