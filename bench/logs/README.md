# Full logs of the model rounds

Everything said between the test script and the models: every question, tool call, tool result and answer. Packed because it is large. The scores are in `../results*/runs.jsonl`.

| Archive | Holds |
|---|---|
| `results9-void-grep-bug-talk` | round 9, first pilot, void because `grep` was broken; with the models' thinking (`reasoning_details`) |
| `results9-talk`, `results10-talk` | rounds 9 and 10, paid models; with their thinking (`reasoning_details`) |
| `results11-easy-talk`, `-hard-talk`, `-handed-talk` | round 11 |
| `results12-talk` to `results19-talk` | rounds 12 to 19. **No thinking text**: the script did not store it |
| `results20-talk` | round 20. The thinking is in `../results20/thinking.jsonl` |
| `results21-talk` | round 21, both ways, hosted Qwen4-35B. The thinking is in `../results21/thinking.jsonl` and `thinking-scmt.jsonl` |
| `results22-talk` | round 22, both ways, hosted DeepSeek V4.1 Flash. The thinking is in `../results22/thinking.jsonl` |
| `results23-talk` | round 23, both ways, hosted Mistral 5 Nano. The thinking is in `../results23/thinking.jsonl` |
| `run-and-server-logs` | output of the test scripts, the model server and the builds. The home folder is written as `~`, the user name as `USER`; nothing else was changed |

Check and unpack, in this folder:

```bash
sha256sum -c SHA256SUMS
```

```bash
tar --zstd -xf results20-talk.tar.zst -C ..
```

The paths inside the talk archives start at the result folder (`results20/talk/`), so `-C ..` puts them back where they were.
