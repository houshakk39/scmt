# Rules, frozen before codemap was written (2026-12-24)

Projects
- Development (may be looked at while building): program01, csv 1.4.0, tar 0.4.46, click.
- Held out (only signatures and first doc lines of a random sample were seen, to write the questions; keys were
  built but not read): fancy-regex 0.16.2, elf 0.8.0, kamadak-exif 0.6.2, jinja2, requests, markdown, and the
  documents of program02.

Callers (keys/*.json, truth.py)
- found = required caller pairs listed / all required pairs. wrong = listed pairs that are neither required nor
  allowed nor unresolvable for the language server / all listed pairs. Same-named functions of one file count
  together. Self calls, module-level calls and Python dunder methods are left out.
- blind = functions with real callers for which the tool shows none. silent = blind and no warning in the answer.

Search (questions.py)
- A question counts when an accepted name and its file (or the document) are in the first 500 / 2500 tokens of the
  default answer (4 characters = 1 token).

Pass mark for codemap, on the held-out projects, all pairs pooled
1. Callers: found and wrong at least as good as codegraph (within 1 percentage point each).
2. Search: at least as many questions as ripwire at 2500 tokens.
3. Tool descriptions for the model: below 1000 tokens.
If 1 or 2 fails, the recommendation stays codegraph + ripwire. Bugs in the scoring may be fixed later, but only in a
separate commit that says so and rescores every tool.
