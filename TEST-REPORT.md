# SCMT test report

Does SCMT help an offline model find its way in code? Rounds 9 and 10, 25 December 2026.

> **Correction (2026-12-25, found after the test): the comparison with text search is not valid as it stands.** The `grep` tool of the test
> script answered "nothing found" whenever a model filtered by a path (`src/net/tcp/stream.rs`) instead of a plain file name, also when the
> text was there. This hit text search only: 303 searches in 105 of 174 runs with Qwen4, 70 searches in 32 of 174 runs with Glimmer. Those runs
> took more steps and tokens, and 18 of Qwen4's 24 and 5 of Glimmer's 6 wrong text answers are among them. In the pairs without the fault SCMT used
> 0.78 (Qwen4, 69 pairs) and 0.63 times (Glimmer, 142 pairs) the tokens, with +7.3 and +0.7 points right answers; those are probably the easier
> questions, so this is no fair result either. **Do not quote "less than half the tokens" or the gain in right answers.** The numbers of the SCMT runs
> themselves (96.0 % and 100 % right) are not affected. A fair number needs the text runs again with a repaired `grep`.

**Result as measured, with the faulty `grep` (withdrawn, see the correction).** On large projects SCMT cut the tokens to less than half (0.45 times with Qwen4, 0.47 times with Glimmer), and both models gave more right answers with it. The gain in right answers was 9.8 and 3.4 points. The mark set before the test was 10, so **the test as a whole is failed for both models**, narrowly for Qwen4. On small projects there was no gain.

## The three marks

All three were needed. They were fixed before any paid run.

|  | Qwen4 35B | Muse Glimmer 1.5 |
|---|---|---|
| Right answers: at least 10 points more with SCMT | **+9.8 points, FAIL** | **+3.4 points, FAIL** |
| Tokens: at most 0.7 times text search | 0.45 times, pass | 0.47 times, pass |
| Neither kind of question more than 5 points worse | +7.1 points, pass | +3.3 points, pass |

## The numbers

58 questions, 3 times each. "Exactly right" means every caller and no wrong one.

|  | Qwen4, SCMT | Qwen4, text | Glimmer, SCMT | Glimmer, text |
|---|---|---|---|---|
| Exactly right | 167 of 174 (96.0 %) | 150 of 174 (86.2 %) | 174 of 174 (100.0 %) | 168 of 174 (96.6 %) |
| Callers found | 1748 of 1764 | 1572 of 1764 | 1764 of 1764 | 1747 of 1764 |
| Wrong callers given | 15 | 26 | 0 | 3 |
| Runs without an answer | 0 | 10 | 0 | 1 |
| Tokens a run | 35,805 | 79,977 | 30,741 | 65,820 |
| Steps a run | 6.3 | 8.4 | 6.1 | 6.8 |
| Seconds a run | 15 | 18 | 9 | 10 |
| Cost a run | $0.0007 | $0.0011 | $0.0048 | $0.0086 |

## What you paid for

|  | Qwen4 35B | Muse Glimmer 1.5 | Together |
|---|---|---|---|
| Round 9, small projects (pilot) | $0.02 | $0.18 | $0.20 |
| Round 10, large projects (full test) | $0.34 | $2.42 | $2.76 |
| All | $0.36 | $2.60 | $2.96 |

Round 9 includes $0.14 for a first pilot that was wasted: the text search tool in Claude's test script was broken, so it had to be run again.

## What to do with it

- **Large projects:** with SCMT both models answered 96 and 100 % right. How much better that is than text search is open until the text runs are repeated.
- **Qwen4 gains most.** With text search it ran out of steps 10 times without an answer; with SCMT 0 times.
- **Small projects:** plain text search is enough. Both models got 10 of 10 either way.

## How far the result goes

- All 60 questions were "which functions call this one?", on tokio, naga, matplotlib and sqlalchemy (105,000 to 231,000 lines). They were chosen to be hard for text search, which favours SCMT.
- Other questions, such as "where is the code that does this?", were not asked on large projects.
- Two questions were dropped because their answer key was wrong: `common-tokio-4` (connect_mio and poll_write do call it, inside a macro block the key missed); `common-sqlalchemy-2` (testing.against does call it, under an import alias the key missed). With them the gains are +9.4 and +3.3 points, so the outcome is the same.
- Keys for shared names and for the Rust projects had only a rough check against the source.

## Every question: names shared by at least 4 functions

Right answers out of 3 tries; anything below 3 is bold.

| Project | Function | Where | Callers | Qwen4, SCMT | Qwen4, text | Glimmer, SCMT | Glimmer, text |
|---|---|---|---|---|---|---|---|
| tokio | `writable` | src/net/unix/stream.rs:577 | 2 | 3/3 | 3/3 | 3/3 | 3/3 |
| naga | `resolve_type` | src/valid/function.rs:315 | 2 | 3/3 | 3/3 | 3/3 | 3/3 |
| matplotlib | `_mpl_modifiers` | matplotlib/backends/_backend_tk.py:412 | 8 | 3/3 | 3/3 | 3/3 | 3/3 |
| sqlalchemy | `_assert_result` | sqlalchemy/testing/suite/test_deprecations.py:44 | 6 | 3/3 | 3/3 | 3/3 | 3/3 |
| tokio | `park_timeout` | src/runtime/driver.rs:72 | 2 | 3/3 | 3/3 | 3/3 | 3/3 |
| naga | `finish` | src/front/wgsl/lower/template_list.rs:31 | 3 | 3/3 | 3/3 | 3/3 | 3/3 |
| matplotlib | `_get_key` | matplotlib/backends/backend_wx.py:719 | 2 | 3/3 | 3/3 | 3/3 | 3/3 |
| sqlalchemy | `against` (dropped) | sqlalchemy/testing/exclusions.py:431 | 2 | **0/3** | **0/3** | **0/3** | **0/3** |
| tokio | `skip_drop` | src/sync/rwlock/owned_write_guard_mapped.rs:37 | 2 | 3/3 | 3/3 | 3/3 | 3/3 |
| naga | `members` | src/proc/overloads/regular.rs:83 | 2 | 3/3 | 3/3 | 3/3 | 3/3 |
| matplotlib | `_get_font` | matplotlib/textpath.py:30 | 4 | 3/3 | 3/3 | 3/3 | 3/3 |
| sqlalchemy | `_copy` | sqlalchemy/ext/hybrid.py:1132 | 6 | 3/3 | 3/3 | 3/3 | 3/3 |
| tokio | `poll_write_ready` (dropped) | src/runtime/io/registration.rs:126 | 9 | **0/3** | **0/3** | **0/3** | **0/3** |
| naga | `extend` | src/ir/block.rs:43 | 12 | 3/3 | **1/3** | 3/3 | **1/3** |
| matplotlib | `_update_buttons_checked` | matplotlib/backends/_backend_gtk.py:286 | 2 | 3/3 | 3/3 | 3/3 | 3/3 |
| sqlalchemy | `_set` | sqlalchemy/ext/hybrid.py:1189 | 6 | 3/3 | 3/3 | 3/3 | 3/3 |
| tokio | `header` | src/runtime/task/raw.rs:245 | 15 | **2/3** | **0/3** | 3/3 | 3/3 |
| naga | `to_hlsl_str` | src/back/hlsl/mod.rs:301 | 2 | 3/3 | 3/3 | 3/3 | 3/3 |
| sqlalchemy | `check` | sqlalchemy/testing/suite/test_reflection.py:2966 | 2 | 3/3 | 3/3 | 3/3 | 3/3 |
| tokio | `local_addr` | src/net/tcp/stream.rs:319 | 2 | 3/3 | 3/3 | 3/3 | **2/3** |
| naga | `add` | src/diagnostic_filter.rs:145 | 3 | 3/3 | 3/3 | 3/3 | 3/3 |
| sqlalchemy | `_from_objects` | sqlalchemy/sql/base.py:235 | 8 | 3/3 | 3/3 | 3/3 | 3/3 |
| tokio | `peer_addr` | src/net/tcp/stream.rs:342 | 2 | 3/3 | **2/3** | 3/3 | 3/3 |
| naga | `write_type` | src/back/wgsl/writer.rs:687 | 6 | 3/3 | 3/3 | 3/3 | 3/3 |
| sqlalchemy | `coerce` | sqlalchemy/orm/path_registry.py:334 | 11 | 3/3 | 3/3 | 3/3 | 3/3 |
| tokio | `upgrade` | src/sync/mpsc/chan.rs:176 | 2 | 3/3 | 3/3 | 3/3 | 3/3 |
| naga | `write_function` | src/back/spv/writer.rs:1260 | 2 | 3/3 | 3/3 | 3/3 | 3/3 |
| tokio | `readable` | src/net/tcp/stream.rs:542 | 2 | 3/3 | 3/3 | 3/3 | 3/3 |
| naga | `compare_types` | src/valid/function.rs:337 | 2 | 3/3 | **2/3** | 3/3 | 3/3 |
| tokio | `downgrade` | src/sync/mpsc/chan.rs:169 | 2 | 3/3 | 3/3 | 3/3 | 3/3 |

## Every question: functions with 10 to 40 callers

| Project | Function | Where | Callers | Qwen4, SCMT | Qwen4, text | Glimmer, SCMT | Glimmer, text |
|---|---|---|---|---|---|---|---|
| tokio | `rt` | src/runtime/time/tests/mod.rs:35 | 10 | 3/3 | 3/3 | 3/3 | 3/3 |
| naga | `resolve` | src/proc/mod.rs:586 | 13 | 3/3 | **1/3** | 3/3 | **1/3** |
| matplotlib | `unit_circle` | matplotlib/path.py:849 | 18 | 3/3 | 3/3 | 3/3 | 3/3 |
| sqlalchemy | `_get_table_key` | sqlalchemy/sql/schema.py:174 | 10 | **2/3** | 3/3 | 3/3 | 3/3 |
| tokio | `available_permits` | src/sync/batch_semaphore.rs:231 | 18 | **2/3** | **1/3** | 3/3 | 3/3 |
| naga | `expect_at_least` | src/front/spv/mod.rs:118 | 17 | 3/3 | 3/3 | 3/3 | 3/3 |
| matplotlib | `_short_float_fmt` | matplotlib/backends/backend_svg.py:99 | 10 | 3/3 | 3/3 | 3/3 | 3/3 |
| sqlalchemy | `format_sequence` | sqlalchemy/sql/compiler.py:7600 | 11 | 3/3 | **2/3** | 3/3 | 3/3 |
| tokio | `run_one` | src/fs/mocks.rs:183 | 32 | 3/3 | 3/3 | 3/3 | 3/3 |
| naga | `start` | src/proc/emitter.rs:10 | 12 | 3/3 | **2/3** | 3/3 | 3/3 |
| matplotlib | `_nums_to_str` | matplotlib/backends/backend_ps.py:72 | 10 | 3/3 | 3/3 | 3/3 | 3/3 |
| sqlalchemy | `_generate_generic_binary` | sqlalchemy/sql/compiler.py:3450 | 15 | 3/3 | 3/3 | 3/3 | 3/3 |
| tokio | `is_complete` | src/runtime/task/state.rs:599 | 12 | 3/3 | 3/3 | 3/3 | 3/3 |
| naga | `get_u32_type_id` | src/back/spv/writer.rs:385 | 24 | 3/3 | **2/3** | 3/3 | 3/3 |
| matplotlib | `_safe_first_finite` | matplotlib/cbook.py:1705 | 11 | 3/3 | 3/3 | 3/3 | 3/3 |
| sqlalchemy | `_reset_memoizations` | sqlalchemy/util/langhelpers.py:1216 | 13 | 3/3 | **2/3** | 3/3 | 3/3 |
| naga | `parse_str` | src/front/wgsl/mod.rs:86 | 33 | 3/3 | 3/3 | 3/3 | 3/3 |
| matplotlib | `generate_EventCollection_plot` | matplotlib/tests/test_collections.py:29 | 12 | 3/3 | 3/3 | 3/3 | 3/3 |
| sqlalchemy | `_extend_numeric` | sqlalchemy/dialects/mysql/base.py:2094 | 10 | 3/3 | 3/3 | 3/3 | 3/3 |
| naga | `load` | src/back/spv/instructions.rs:497 | 19 | 3/3 | 3/3 | 3/3 | **2/3** |
| matplotlib | `example_pcolor` | matplotlib/tests/test_constrainedlayout.py:31 | 12 | 3/3 | 3/3 | 3/3 | 3/3 |
| sqlalchemy | `state_str` | sqlalchemy/orm/base.py:356 | 26 | **0/3** | 3/3 | 3/3 | 3/3 |
| naga | `variable` | src/back/spv/instructions.rs:479 | 13 | 3/3 | **0/3** | 3/3 | 3/3 |
| matplotlib | `unit_regular_star` | matplotlib/path.py:815 | 13 | **2/3** | 3/3 | 3/3 | 3/3 |
| sqlalchemy | `asbool` | sqlalchemy/util/langhelpers.py:1332 | 18 | 3/3 | **2/3** | 3/3 | 3/3 |
| naga | `call` | src/proc/namer.rs:177 | 22 | 3/3 | **1/3** | 3/3 | 3/3 |
| matplotlib | `_half_fill` | matplotlib/markers.py:508 | 11 | 3/3 | **1/3** | 3/3 | 3/3 |
| sqlalchemy | `_prepared_index_name` | sqlalchemy/sql/compiler.py:6784 | 10 | 3/3 | 3/3 | 3/3 | 3/3 |
| naga | `function_call` | src/back/spv/instructions.rs:622 | 10 | 3/3 | 3/3 | 3/3 | 3/3 |
| matplotlib | `from_bounds` | matplotlib/transforms.py:797 | 23 | 3/3 | **2/3** | 3/3 | 3/3 |
