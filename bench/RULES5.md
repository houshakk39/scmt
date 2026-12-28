# Round 5: the six steps of plan.md. Fixed before any of it was written (2026-12-25)

Old = commit 972ac73 (binary `bench/work/bin/old5`). New = the finished version, frozen in a commit before the held-out runs. Each held-out
run happens once. A failed mark is reported as failed. A project whose key cannot be built is dropped and named.

## 1. Build settings (C)
Development: the round 4 projects (program07 if its copy can be made, program03, program04, program05). Key: `ckey.py`, vendor code included.
Held out, code not opened, only file names and compiler flags seen: `program06`, the only STM32 project left that is new. The
variants of program03 and program05 in Documents are near copies of projects already used: run for information, no mark.
1. held out: found at least 99 % and not lower than old.
2. held out: wrong at most 0.5 % and not higher than old.
3. held out: silently incomplete answers at most 1 %. A caller listed under "not in your build" that the compiler does call counts as a miss.
4. development, all pooled: at least 15 of the 22 wrong callers of round 4 gone, and found not lower than old.
5. without build files the answers are the same as old (copy of a project without them).

## 2. Shorter document answers
6. mean answer on the 18 questions of round 4 at most 1.3 times the version before round 4 (265 tokens, so at most 345).
7. the first 3 places are the same as old for every one of these questions and for 10 new questions on documents not used before.
8. code search score (`rank.py`) not lower than old.

## 3. Several levels
Truth: the closure of the same compiler key (C) on the held-out project, no other tool.
9. `impact`: of all functions that reach the asked one in the key, at least 97 % listed, or the answer carries a warning.
10. `path`: for 200 random pairs (seed 5), agrees with the key on "a chain exists" in at least 97 %; every step of a printed chain is an
    edge of the graph.

## 4. C++ and ESP32
C++ key: `g++ -O0 -fcallgraph-info` (g++ 15) on projects chosen by name and size, code not opened. Development: tinyxml2, pugixml.
Held out: jsoncpp, yaml-cpp, leveldb. ESP32 key: `xtensa-esp32-elf-g++ -O0` and `objdump`, on libraries of the installed Arduino
framework. Development: WebServer. Held out: WiFi, Update, Preferences, HTTPClient. Direct calls between project functions only; calls the
compiler makes by itself (constructors, destructors, operators) are left out on both sides.
11. C++: found at least 95 %, wrong at most 2 %, silently incomplete at most 3 %.
12. ESP32: the same marks.
There was no score before, so a failed mark here is a finding, not a step back.

## 5. Rust and Python
Development: all projects of rounds 1 to 3, png included. Held out: Rust semver, hex, httparse, fastrand (newest version on crates.io);
Python idna, packaging, tomlkit, tabulate (newest on PyPI). Key as in round 3.
13. held out: silently incomplete at most 1 % and not more than old. 14. found not lower and wrong not higher than old by more than 0.1 points.
15. the `read_be` answer in png lists the 11 callers or warns.

## 6. Speed
16. after changing one file, the answer inside the MCP server is byte for byte the answer of a fresh start (50 random edits on 3 projects).
17. on the largest folder of round 3 the second answer after a change takes at most half the time of the first.

## Always
18. `cargo test --release` passes. 19. Rust and Python answers on the development projects unchanged except where step 5 changes them on purpose.
