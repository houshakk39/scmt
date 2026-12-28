# Round 8, part 1: results on the old questions (2026-12-25). They choose a candidate, they prove nothing.

| | A now | B blink-8M | C blink-code | D both |
|---|---|---|---|---|
| code, first 3 (36) | 19 | 20 | **25** | 24 |
| documents, first 3 (18) | 14 | 12 | **14** | 12 |
| total | 33 | 32 | **39** | 36 |
| code in 500 tokens (36) | 33 | 31 | 34 | 34 |
| program, MB | 40.9 | 18.4 | 27.6 | 36.0 |

Choice by RULES8.md: **C, blink-code-16M-int8**. B and D find fewer document sections than A, so they do not qualify.
Weak point: C is slower on a small project in a running server, 42 ms instead of 25 (1.7 times; limit of part 2: 1.2). As a command 163
instead of 140 ms (1.16 times). On the large project it is faster.
Loader with the files of A: 66 of 66 answers the same as the old program. `model2vec-rs` 0.6.1: lowest cosine 0.999999 on 3000 lines, for
A, B and C. Full output: `score.txt`, `speed.txt`.

Files from huggingface.co/minishlab: blink-8M-int8 at 77b76fc18377f652b55eced0e361fe17f72ea71d, blink-code-16M-int8 at
fab6ed20c9564d7c2b285cabcb977b21544bcd2c. SHA-256:
```
3d6747b061a4997f761821afeb3557432d4427bd7905390ebf2da58a1d31af36  blink-8M-int8/model.safetensors
afaf3ca9c7b23fe7f15f2b815b3c506f2aa2440c0d0482a2d5c2e453c09aa625  blink-code-16M-int8/model.safetensors
37cd76732f3877bd1863b9dbc209984ebd70f8361e4e322f8d06426848e0ced1  blink-8M-int8/tokenizer.json
e045b2a8f3fefb32d2a3e3a0b50ef7c9bfa019387513d80cbb17bc4368d964d1  blink-code-16M-int8/tokenizer.json
```
