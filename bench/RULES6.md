# Round 6: C++ test macros and calls on unknown types. Fixed before any code was written (2026-12-25)

Old = commit 2449574 (binary `bench/work/bin/new5`, the installed one). New = the finished version, frozen in a commit before the held-out
runs. Each held-out run happens once. A failed mark is reported as failed. A project whose key cannot be built is dropped and named.
Key and score: `cppkey.py` as in round 5, unchanged.

Development (their code may be read): tinyxml2, pugixml, and round 5's used-up jsoncpp, yaml-cpp, leveldb; ESP32 WebServer, WiFi, Update,
Preferences, HTTPClient.
Held out, chosen by name and test style, code not opened: re2 (2022-06-01, own test macros), SQLiteCpp 3.3.1 (gtest), cxxopts 3.1.1
(Catch), benchmark 1.8.3 (gtest and its own macros). Downloaded only after the owner's OK.

Held out, each project by itself:
1. found at least 95 %.
2. wrong at most 2 %.
3. silently incomplete at most 3 %.
4. found not lower and wrong not higher than old by more than 0.1 points.

Development:
5. jsoncpp, yaml-cpp, leveldb: each reaches marks 1 to 3; `checkMemberCount` in jsoncpp lists its caller.
6. tinyxml2, pugixml and the five ESP32 libraries: found not lower, wrong and silently incomplete not higher than old.
7. the STM32 projects of rounds 4 and 5: found, wrong and silently missing not worse than old.

Always:
8. Rust and Python answers byte for byte the same as old. 9. `cargo test --release` passes.
