# SCMT: smart code mapping tool

**Who calls this function? Where is the code that does X?** SCMT answers both, offline, from your current source files.
Rust, Python and C (C++ is experimental), plus Arduino `.ino` and Markdown. One program, as a command line tool and as an MCP server for AI models.

| | |
|---|---|
| **Program size** | 27.7 MB, one file, search model built in |
| **Source** | about 3,000 lines of Rust |
| **Setup** | no index, no database, nothing to refresh, no network |
| **Speed** | 1.46 million lines of Rust: 7 s; 3 s after an edit through `scmt mcp` |
| **Honesty** | a `callers` answer says when it could not be sure (`INCOMPLETE`) |
| **Tested** | 23 rounds, 3,332 model runs, failures included |

**Contents:** [Why use it](#why-use-it) · [Results](#results) · [Install](#install) · [Use](#use) · [With an AI model](#use-it-with-an-ai-model) · [Repo map](#repo-map) · [All tests](#all-tests) · [Limits](#limits)

## Why use it
- **A list of callers, not a list of text matches.** `grep` shows every line with the word; SCMT shows which function calls which.
- **Very few false callers** in Rust, Python and C.
- **Nothing to maintain.** Edit a file and the next answer already includes it.
- **Private.** Your code stays on your machine.
- **Helps a small model on a large project.** In the main test a 4B model on a 4 GB card got 81 of 98 right with SCMT and 59 with text search.

It does **not** help every model: see the results below.

## Results

### Without a model: how good are the lists?
![Real callers found: SCMT 97.5%, ripwire 90.8%, codegraph 89.3%](docs/callers.svg)
![Wrong callers: SCMT under 0.1%, codegraph 2.5%, ripwire 10.1%](docs/wrong-callers.svg)

| Measured against the compiler or type checker | Real callers found | Answers that miss a caller without a warning |
|---|---|---|
| C (STM32) | 99.7 to 100 % | none |
| Rust and Python | 98.8 % | 0.4 % |
| C++, ESP32 Arduino libraries | 98.9 to 100 % | 0 to 1.2 % |
| C++, other projects | 77 to 98 % (earlier rounds from 50 %) | 0.7 to 3.5 % (earlier 1 to 5 %) |

### With a model: SCMT against text search
![Share of questions right, by model, with SCMT and with text search](docs/accuracy.svg)

| Model | With SCMT | Text search | Outcome |
|---|---|---|---|
| Qwen3.5-4B, local, 4 GB card (round 20) | **81** of 98 | 59 of 98 | all pass marks reached |
| Qwen4 35B, hosted (round 21) | **93** of 98 | 84 of 98 | missed the 10-question mark by one |
| DeepSeek V4.1 Flash (round 22) | 74 of 98 | **84** of 98 | SCMT did worse |
| Mistral 5 Nano (round 23) | 35 of 40 | 35 of 40 | tie |

![Round 20 by project size](docs/by-size.svg)

| Round 20, local 4B model | With SCMT | Text search |
|---|---|---|
| Callers found | 512 of 549 | 223 of 549 |
| Wrong callers | 7 | 35 |
| No answer | 4 | 22 |
| Seconds a question (average) | 72 | 171 |
| Tool calls a question | 3.6 | 11.5 |

![Tokens a question by model](docs/tokens.svg)

Some early rounds also used the author's private projects. Those appear under made-up names (`program01`, `program02`, …), so their parts cannot be rebuilt from this repository.

The questions come from this project's own test set, each model ran each question once, and the same assistant that helped build the tool wrote the tests.
Read [FULL-REPORT.md](FULL-REPORT.md) before quoting a number. The rules of each round were committed before its counted runs in the development history, which is not part of this repository; the exceptions are noted in the report.

## Install
You need [Rust](https://rustup.rs) 1.85 or newer and a C compiler (`build-essential` on Ubuntu, Xcode command line tools on macOS). Built and tested on Linux.

**1. Download**
```bash
git clone https://github.com/houshakk39/scmt.git
```
**2. Go into the folder**
```bash
cd scmt
```
**3. Build and install** (puts `scmt` in `~/.cargo/bin`)
```bash
cargo install --path .
```
**4. Check it works**
```bash
scmt callers is_test
```
Run inside this folder, it answers:
```text
src/answer.rs:12 is_test — 3 callers
  src/answer.rs:210 Project::callers
  src/answer.rs:259 Project::search
  src/levels.rs:44 Project::impact
This project has no test folders or test files among the code read.
```

## Use
Go to your project folder and ask:

| Question | Command |
|---|---|
| Where is the code that does this? | `scmt search "stop when it takes too long"` |
| Who calls it? (before changing it) | `scmt callers parse_config` |
| What does it call? | `scmt callees parse_config` |
| What could break if I change it? | `scmt impact parse_config` (callers of callers, 3 levels; `--depth 5` goes further) |
| Can this code reach that code? | `scmt path main parse_config`; from any interrupt: `scmt path '*_IRQHandler' HAL_Delay` |
| Show me the code | `scmt show parse_config` |
| What is in this file? | `scmt outline src/reader.rs` |
| Which files are there? (tool server only) | `list_files` |

If a name exists several times, say which: `Reader::parse` or `src/reader.rs::parse`. Options: `--limit N`, `--root DIR`, and `--json` for `callers`, `impact` and `path`.

## Use it with an AI model
`scmt mcp` offers the same questions as tools (MCP over stdio). In Claude Code:
```bash
claude mcp add scmt -- scmt mcp
```
In other MCP clients, add a server with command `scmt` and argument `mcp`, started in the project folder. Each tool also takes `project`, the full path of another folder.

## Reading the answer
- **likely**: the type is unknown, but only one function has this name.
- **INCOMPLETE** (first line of a `callers` answer): these places may call it too, and SCMT could not tell. They are UNVERIFIED: not confirmed as callers. Read them before you rely on the list. No such line usually means the list is complete, but not always: search for the name as text before you delete a function or change how it is called.
- **n more call one of its implementations**: for a trait function, calls that name one type, such as `u32::parse_at`.
- **Note**: code outside the project may call it (an external trait, a decorator).

## C and C++ (STM32, ESP32)
- **Vendor folders are skipped** and named in the answer when they matter: CMSIS, `STM32*_HAL_Driver`, `Middlewares/ST` and `Third_Party`,
  `managed_components`, `.pio`, LVGL, FreeRTOS, FatFs, lwIP, mbedTLS, ESP-IDF, U8g2, TinyUSB, CMake build folders. `--vendor` reads them
  too; to ask about one library, give its folder as the project. More folders to skip go in a `.scmtignore` file (written like `.gitignore`).
- If skipped code or an assembly startup file uses the function, the answer says INCOMPLETE and shows where. HAL callbacks and `main` are typical.
- **Build settings** are read from `compile_commands.json`, CubeIDE's makefiles or `.cproject`, so calls in code your build leaves out are
  listed apart. With several configurations it takes Debug; `--build Release` picks another.
- **[only if X]**: this call stands inside `#if X`, and SCMT could not tell whether your build uses it. Without build settings it reads every branch.
- **(macro)**: the caller is a macro. **N more through LOG, CHECK**: the functions that use those macros, at most 40, then a count.
- **passed on or mentioned, not called**: for example a task given to `xTaskCreate`, or a callback.
- Names glued together with `##` are followed where the macro is used; SCMT warns when it could not read such a place.
- When the build's own view matters, use clangd with the build's `compile_commands.json`. ESP-IDF writes that file in `build/`; for a
  CubeIDE makefile project use `bear -- make`. SCMT does not install or start clangd.

## Repo map
```text
scmt/
├── src/                  the tool
│   ├── main.rs           commands and options
│   ├── mcp.rs            the same commands as MCP tools
│   ├── answer.rs         short answers that say what they do not know
│   ├── graph.rs          what every language reader produces
│   ├── rust.rs           Rust
│   ├── python.rs         Python
│   ├── c.rs              C and C++
│   ├── build.rs          C and C++ build settings
│   ├── levels.rs         impact and path
│   ├── search.rs         search by keyword and meaning
│   └── vendor.rs         which folders are other people's code
├── models/               the small word model used by search
├── bench/                the benchmark: rules, scripts, answer keys, results, logs
├── docs/                 charts of this page and their script
├── FULL-REPORT.md        every round, every number
├── REPORT.md             results of the tool itself
└── TEST-REPORT*.md       reports of the model rounds
```

## All tests
| Read this | For |
|---|---|
| [FULL-REPORT.md](FULL-REPORT.md) | everything: 23 rounds, costs, mistakes made, how far to trust it |
| [bench/FAILED.md](bench/FAILED.md) | every failed model run, by name |
| [REPORT.md](REPORT.md) | the tool without a model (rounds 1 to 8) |
| [TEST-REPORT.md](TEST-REPORT.md), [local](TEST-REPORT-LOCAL.md), [local 2](TEST-REPORT-LOCAL-2.md) | the earlier model rounds |
| [bench/logs](bench/logs/README.md) | every question, tool call and answer, packed |
| [bench/keys](bench/keys) | answer keys from rust-analyzer, Pyright and gcc |

| Round | What was tested | Rules | Scores and raw data | Full talk logs |
|---|---|---|---|---|
| 1 | SCMT against codegraph and ripwire | [rules](bench/RULES.md) | [report](REPORT.md) | – |
| 2 | Can a caller list be trusted? | [rules](bench/RULES2.md) | [results](bench/results2) | – |
| 3 | Generic calls in Rust | [rules](bench/RULES3.md) | [results](bench/results3) | – |
| 4 | C, and search in documents | [rules](bench/RULES4.md) | [results](bench/results4) | – |
| 5 | Six improvements | [rules](bench/RULES5.md) | [results](bench/results5) | – |
| 6 | C++ test macros | [rules](bench/RULES6.md) | [results](bench/results6) | – |
| 7 | C++ calls hidden in macros | [rules](bench/RULES7.md) | [results](bench/results7) | – |
| 8 | Smaller search model | [rules](bench/RULES8.md) | [results](bench/results8) | – |
| 9 | Two large models, small projects | [rules](bench/RULES9.md) | [results](bench/results9) | [talk](bench/logs/results9-talk.tar.zst), [void-grep-bug-talk](bench/logs/results9-void-grep-bug-talk.tar.zst) |
| 10 | The same, large projects | [rules](bench/RULES10.md) | [results](bench/results10) | [talk](bench/logs/results10-talk.tar.zst) |
| 11 | Two tiny local models | [rules](bench/RULES11.md) | [results](bench/results11) | [easy-talk](bench/logs/results11-easy-talk.tar.zst), [handed-talk](bench/logs/results11-handed-talk.tar.zst), [hard-talk](bench/logs/results11-hard-talk.tar.zst) |
| 12 | Small models, answer handed over | [rules](bench/RULES12.md) | [results](bench/results12) | [talk](bench/logs/results12-talk.tar.zst) |
| 13 | Faster server, drafter | [rules](bench/RULES13.md) | [results](bench/results13) | [talk](bench/logs/results13-talk.tar.zst) |
| 14 | No thinking | [rules](bench/RULES14.md) | [results](bench/results14) | [talk](bench/logs/results14-talk.tar.zst) |
| 15 | Repeats | [rules](bench/RULES15.md) | [results](bench/results15) | [talk](bench/logs/results15-talk.tar.zst) |
| 16 | 4B with thinking | [rules](bench/RULES16.md) | [results](bench/results16) | [talk](bench/logs/results16-talk.tar.zst) |
| 17 | Without SCMT (internal only) | [rules](bench/RULES17.md) | [results](bench/results17) | [talk](bench/logs/results17-talk.tar.zst) |
| 18 | 4B alone, 20 questions | [rules](bench/RULES18.md) | [results](bench/results18) | [talk](bench/logs/results18-talk.tar.zst) |
| 19 | Five known questions | [rules](bench/RULES19.md) | [results](bench/results19) | [talk](bench/logs/results19-talk.tar.zst) |
| 20 | **Main test: 4B alone, 98 questions** | [rules](bench/RULES20.md) | [results](bench/results20) | [talk](bench/logs/results20-talk.tar.zst) |
| 21 | Hosted 35B, 98 questions | [rules](bench/RULES21.md) | [results](bench/results21) | [talk](bench/logs/results21-talk.tar.zst) |
| 22 | DeepSeek V4.1 Flash, 98 questions | [rules](bench/RULES22.md) | [results](bench/results22) | [talk](bench/logs/results22-talk.tar.zst) |
| 23 | Mistral 5 Nano, 40 questions | [rules](bench/RULES23.md) | [results](bench/results23) | [talk](bench/logs/results23-talk.tar.zst) |

To unpack a log: `tar --zstd -xf bench/logs/results20-talk.tar.zst`. To check the totals again: `python3 bench/fullreport.py` (read its first lines first).

## Limits

How complete is a `callers` list? Measured against the compiler or type checker, on projects not used while building:

| Language | Real callers found | Answers that miss a caller without a warning |
|---|---|---|
| C (STM32) | 99.7 to 100 % | none |
| Rust and Python | 98.8 % | 0.4 % |
| C++, Arduino libraries for ESP32 | 98.9 to 100 % | 0 to 1.2 % |
| C++, other projects | **77 to 98 %** (earlier rounds: 50 to 99.8 %) | **0.7 to 3.5 %** (earlier: 1 to 5 %) |

- **Do not trust a C++ list as complete; use clangd when it matters.** Calls behind macros such as `LOG(...)` are followed, but templates,
  macros defined inside a function and types that cannot be worked out still hide callers. Search for the name as text too.
- The bodies of C++ tests are read as part of their test class (`TEST_F`, `TEST_P`, `TYPED_TEST`, `TEST_CASE_METHOD`, `BENCHMARK_F`).
- Without build settings, calls inside switched-off log macros are listed too.
- Templates, and overloads with the same number of arguments, are not told apart.
- Rust: a function with several `#[cfg]` versions gets the same callers for each version, whichever one your build uses.
- Calls made by macro-generated code, `getattr` and other dynamic tricks are not seen.

Very large projects take seconds: 1.46 million lines of Rust 7 s, and 3 s after an edit when used through `scmt mcp`.

## Credits
SCMT stands on other people's work:

| What | Who | Used for | Licence |
|---|---|---|---|
| [tree-sitter](https://github.com/tree-sitter/tree-sitter), tree-sitter-rust, tree-sitter-python, tree-sitter-c, tree-sitter-cpp | the tree-sitter authors | reading the code | MIT |
| [blink-code-16M-int8](https://huggingface.co/minishlab/blink-code-16M-int8) (`models/`) | MinishLab | word model for `search` | MIT |
| [ignore](https://github.com/BurntSushi/ripgrep/tree/master/crates/ignore) | Andrew Gallant (BurntSushi) | finding files, respecting `.gitignore` | Unlicense or MIT |
| [serde_json](https://github.com/serde-rs/json) | the serde authors | JSON | MIT or Apache-2.0 |

The idea of a code map for AI models comes from earlier tools, among them codegraph, ripwire and infigraph; none of their
source code was knowingly copied. `search` uses the published BM25 ranking together with word vectors. The benchmark's
answer keys come from rust-analyzer, Pyright and gcc. Their licence texts are in `THIRD-PARTY-LICENSES.md`.

## Licence
MIT, see `LICENSE`. The benchmark logs in `bench/` quote code from other projects; that code stays under those projects' licences.
