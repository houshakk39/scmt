"""Marks 16 and 17 of RULES5.md: a server that keeps parsed files must answer like one just started.
again.py BINARY edits N PROJECT...   N random edits on a copy of each project; every answer compared byte for byte
again.py BINARY time PROJECT         first answer, and the answer after one file changed (3 runs)"""
import json, os, random, re, shutil, subprocess, sys, tempfile, time
class Server:
    def __init__(s, binary, root):
        s.p = subprocess.Popen([binary, "mcp", "--root", root], stdin=subprocess.PIPE, stdout=subprocess.PIPE, text=True); s.n = 0
    def ask(s, tool, **a):
        s.n += 1; s.p.stdin.write(json.dumps({"jsonrpc": "2.0", "id": s.n, "method": "tools/call", "params": {"name": tool, "arguments": a}}) + "\n"); s.p.stdin.flush()
        return json.loads(s.p.stdout.readline())["result"]
    def close(s): s.p.stdin.close(); s.p.wait()
EXT = (".rs", ".py", ".c", ".h", ".cpp", ".hpp", ".cc", ".md")
def files(d): return sorted(os.path.join(r, f) for r, _, fs in os.walk(d) for f in fs if f.endswith(EXT) and "/.git/" not in r + "/")
def read(p): return open(p, encoding="utf-8", errors="surrogateescape", newline="").read()
def write(p, t): open(p, "w", encoding="utf-8", errors="surrogateescape", newline="").write(t)
def names(d):
    v = set()
    for p in files(d): v |= set(re.findall(r"\b(?:fn|def)\s+(\w+)", read(p))) | (set(re.findall(r"^\w[\w\s\*:]*?\b(\w+)\s*\([^;]*$", read(p), re.M)) if not p.endswith((".rs", ".py", ".md")) else set())
    return sorted(v)
def edit(d, r, k):
    fs = [f for f in files(d) if not f.endswith(".md")]; p = r.choice(fs); t = read(p); L = t.split("\n"); ex = os.path.splitext(p)[1]; what = r.choice(["cut", "double", "call", "add", "delete", "move", "macro", "rename", "touch", "doc"])
    new = {".rs": f"\npub fn extra_{k}() {{ %s }}\n", ".py": f"\ndef extra_{k}():\n    %s\n"}.get(ex, f"\nvoid extra_{k}(void) {{ %s; }}\n"); ns = names(d)
    if what == "cut": i = r.randrange(len(L)); del L[i:i + r.randint(1, 12)]; write(p, "\n".join(L))
    elif what == "double": i = r.randrange(len(L)); j = i + r.randint(1, 12); write(p, "\n".join(L[:j] + L[i:]))
    elif what == "call": write(p, t + new % (r.choice(ns) + "()"))
    elif what == "add": write(os.path.join(os.path.dirname(p), f"added_{k}{ex}"), new % (r.choice(ns) + "()"))
    elif what == "delete": os.remove(p)
    elif what == "move": os.rename(p, os.path.join(os.path.dirname(p), f"moved_{k}{ex}"))
    elif what == "macro": # C: changes how every file is parsed; elsewhere a new comment
        if ex in (".rs", ".py"): write(p, ("// " if ex == ".rs" else "# ") + f"note {k}\n" + t)
        else: ids = re.findall(r"\b[A-Z_][A-Z0-9_]{3,}\b", t) or ["NOTHING_X"]; write(p, f"#define {r.choice(ids)}{r.choice(['', ' namespace a {', ' }', ' 1'])}\n" + t)
    elif what == "rename": n = r.choice(ns); write(p, re.sub(rf"\b{n}\b", n + "_x", t))
    elif what == "touch": os.utime(p, (time.time(), time.time() + k))
    else: write(os.path.join(d, f"NOTE_{k}.md"), f"# Note {k}\n\nAbout {r.choice(ns)} and {r.choice(ns)}.\n")
    return what + " " + os.path.relpath(p, d)
if sys.argv[2] == "edits":
    bad = asked = 0
    for q in sys.argv[4:]:
        r = random.Random(5); t = tempfile.mkdtemp(); d = os.path.join(t, "p"); shutil.copytree(q, d, ignore=shutil.ignore_patterns(".git", "target"), symlinks=True); live = Server(sys.argv[1], d); live.ask("search", query="read"); b0 = bad; kinds = {}
        for k in range(int(sys.argv[3])):
            e = edit(d, r, k); kinds[e.split()[0]] = kinds.get(e.split()[0], 0) + 1; ns = names(d); fs = [os.path.relpath(f, d) for f in files(d)]; new = Server(sys.argv[1], d)
            qs = [("callers", {"name": n}) for n in r.sample(ns, min(12, len(ns)))] + [("callees", {"name": n}) for n in r.sample(ns, min(6, len(ns)))] + [("impact", {"name": n}) for n in r.sample(ns, min(3, len(ns)))] + [("path", {"from": r.choice(ns), "to": r.choice(ns)}), ("search", {"query": r.choice(ns).replace("_", " ")}), ("show", {"name": r.choice(ns)}), ("outline", {"file": r.choice(fs)})]
            for n, a in qs:
                asked += 1
                if live.ask(n, **a) != new.ask(n, **a): bad += 1; print("DIFFERENT", os.path.basename(q.rstrip("/")), k, e, n, a)
            new.close()
        live.close(); shutil.rmtree(t); print(f"{q}: {sys.argv[3]} edits {kinds}, different answers {bad - b0}")
    print(f"total: {asked} answers compared, {bad} different")
else:
    for _ in range(3):
        s = Server(sys.argv[1], sys.argv[3]); p = max((f for f in files(sys.argv[3]) if f.endswith(".rs")), key=os.path.getsize); old = read(p); T = time.time(); s.ask("callers", name="reset"); a = time.time() - T
        try: write(p, old + "\nfn extra_one() {}\n"); T = time.time(); s.ask("callers", name="reset"); b = time.time() - T; T = time.time(); s.ask("callers", name="reset"); c = time.time() - T
        finally: write(p, old)
        s.close(); print(f"first {a:.2f} s, after a change {b:.2f} s ({100 * b / a:.0f} %), unchanged {c:.2f} s; changed {os.path.relpath(p, sys.argv[3])}, {len(old)} bytes")
