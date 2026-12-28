# Round 4: C/C++ and document search. Fixed before any of it was written (2026-12-25)

## Documents
The ten `program02` questions and the two program01 ones have been seen: development only. Held out: `bench/docq.py`, 18 questions on five
unused documents (jiff DESIGN and PLATFORM, exr GUIDE, aho-corasick DESIGN, ureq README), copied into one folder. The questions were
written from the documents before SCMT was run on them. An answer counts if the place it names lies inside the accepted section.
Old = commit ce8c13d. New = the finished version. Run once.
1. Right section among the first 3 places: more than old, and at least 13 of 18.
2. `program02` at 500 tokens: above 6 of 10 (development, no proof).
3. Code search questions (24 + 12): no fewer than old.
4. Mean answer at most 1.3 times old.

## C
The answer key is gcc's own call graph (`arm-none-eabi-gcc -O0 -fcallgraph-info`) for the settings of the project's CubeIDE build:
direct calls only, one build configuration. Development: `program07`. Held out, code not opened, only folder names seen: `program03`,
`program04`, `program05`. Files that do not compile alone are left out and counted.
Run with the vendor code included (`--vendor`), so that there are enough calls. A call through a macro counts as found if SCMT lists the
macro as the caller and the function as a user of that macro.
5. found at least 95 %.
6. wrong below 1 %. A caller at a line inside `#if` that this build leaves out is counted apart, not as wrong.
7. answers that miss a caller without any warning: at most 1 %.
No key exists for C++ and ESP32: those are only tried by hand, and the report says so.
8. Rust and Python: callers output on the development projects unchanged.
A failed mark is reported as failed.
