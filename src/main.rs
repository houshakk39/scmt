//! SCMT (smart code mapping tool): who calls what, and where is it. Offline, no index file, always reads the current source.
mod answer; mod build; mod c; mod graph; mod levels; mod mcp; mod python; mod rust; mod search; mod vendor;
use graph::*;
use std::collections::HashMap;

/// Work on parts of `v` in parallel; the results stay in order.
fn in_parts<T: Send, R: Send>(v: Vec<T>, part: usize, work: impl Fn(Vec<T>) -> Vec<R> + Sync) -> Vec<R> {
    let mut v = v.into_iter(); let work = &work;
    std::thread::scope(|s| { let mut h = vec![]; loop { let c: Vec<T> = v.by_ref().take(part).collect(); if c.is_empty() { break } h.push(s.spawn(move || work(c))) } h.into_iter().flat_map(|x| x.join().unwrap()).collect() })
}
/// Read every source file below `root` (respecting .gitignore) and work out who calls what.
/// `old`: the files and the C macros of the last time; what has not changed is not parsed again.
/// `all`: the vendor folders too. `choice`: the build configuration to follow (Debug, Release).
pub fn load(root: &std::path::Path, all: bool, choice: &str, old: Option<(Vec<Source>, c::Noise)>) -> (Vec<Source>, Graph, Option<build::Build>, c::Noise) {
    let mut paths = vec![]; let mut crates = HashMap::new(); let mut assembly = vec![]; let (files, skipped) = vendor::walk(root, all);
    for e in files {
        if e.metadata().is_ok_and(|m| m.len() > 2_000_000) { continue }
        let p = e.path(); let rel = p.strip_prefix(root).unwrap_or(p).to_string_lossy().to_string(); let ex = p.extension().and_then(|x| x.to_str()).unwrap_or("");
        if e.file_name() == "Cargo.toml" && let Ok(t) = std::fs::read_to_string(p) && let Some(n) = t.split("[package]").nth(1).and_then(|s| s.lines().find_map(|l| l.trim().strip_prefix("name")?.trim().strip_prefix('=').map(|v| v.trim().trim_matches('"').replace('-', "_")))) { crates.insert(n, rel.trim_end_matches("Cargo.toml").trim_end_matches('/').to_string()); }
        let lang = match ex { "rs" => Lang::Rust, "py" => Lang::Python, "txt" if rel.ends_with("CMakeLists.txt") => continue, "md" | "rst" | "txt" => Lang::Doc, "s" | "S" => { assembly.push(rel); continue } _ if c::is_c(ex) => Lang::C, _ => continue }; paths.push((rel, p.to_path_buf(), lang));
    }
    paths.sort();
    let n = std::thread::available_parallelism().map_or(4, |x| x.get()); let part = paths.len().div_ceil(n).max(1);
    // every file is read; one whose text is the same as last time keeps its tree
    let (mut had, before) = old.map_or((HashMap::new(), None), |(v, n)| (v.into_iter().map(|s| (s.path.clone(), s)).collect::<HashMap<_, _>>(), Some(n)));
    let jobs: Vec<_> = paths.into_iter().map(|(rel, p, lang)| { let o = had.remove(&rel).filter(|s| s.lang == lang); (rel, p, lang, o) }).collect(); drop(had);
    let mut src: Vec<Source> = in_parts(jobs, part, |c| c.into_iter().filter_map(|(path, p, lang, o)| { let text = String::from_utf8_lossy(&std::fs::read(p).ok()?).into_owned();
        if let Some(o) = o && o.text == text { return Some(o) }
        let defines = if lang == Lang::C { c::defines(&text) } else { vec![] }; Some(Source { path, text, tree: None, lang, cut: vec![], spaces: vec![], macros: HashMap::new(), defines }) }).collect());
    // C: macros that disturb the parser have to be known before the first file is parsed; when they change, all C files are parsed again
    let noise = c::noise(&src.iter().flat_map(|s| s.defines.iter().cloned()).collect::<Vec<_>>());
    if before.as_ref().is_some_and(|b| *b != noise) { for s in &mut src { if s.lang == Lang::C { s.tree = None; } } }
    let todo: Vec<usize> = (0..src.len()).filter(|i| src[*i].tree.is_none() && src[*i].lang != Lang::Doc).collect();
    let todo: Vec<(usize, Source)> = todo.into_iter().map(|i| (i, std::mem::take(&mut src[i]))).collect(); let part = todo.len().div_ceil(n).max(1);
    for (i, s) in in_parts(todo, part, |c| {
        let parser = |l: tree_sitter::Language| { let mut p = tree_sitter::Parser::new(); p.set_language(&l).unwrap(); p };
        let (mut rs, mut py, mut cc, mut cpp) = (parser(tree_sitter_rust::LANGUAGE.into()), parser(tree_sitter_python::LANGUAGE.into()), parser(tree_sitter_c::LANGUAGE.into()), parser(tree_sitter_cpp::LANGUAGE.into()));
        c.into_iter().map(|(i, mut s)| { match s.lang {
            Lang::Rust => { let (t, m) = rust::open_macros(&s.text, &mut rs); s.tree = rs.parse(&t, None); s.macros = m; } Lang::Python => s.tree = py.parse(&s.text, None), Lang::Doc => {}
            Lang::C => { let (t, n) = c::hide(&s.text, &noise); s.spaces = n; let (t, g) = c::prepare(&t); s.cut = g; let ex = s.path.rsplit('.').next().unwrap_or(""); let p = if c::is_cpp(ex, &s.text) { &mut cpp } else { &mut cc }; p.set_included_ranges(&c::worth_reading(&t)).unwrap(); s.tree = p.parse(&t, None); } } (i, s) }).collect() }) { src[i] = s; }
    let mut g = rust::Rust::new(&src, crates).run(); let p = python::Python::new(&src, g.funcs.len()).run();
    g.funcs.extend(p.funcs); g.types.extend(p.types); g.edges.extend(p.edges); g.open.extend(p.open); g.seen.extend(p.seen); g.broken.extend(p.broken);
    let p = c::C::new(&src, g.funcs.len()).run(); g.funcs.extend(p.funcs); g.types.extend(p.types); g.edges.extend(p.edges); g.open.extend(p.open); g.seen.extend(p.seen); g.broken.extend(p.broken); g.outside = p.outside; g.paste = p.paste;
    g.assembly = assembly; g.skipped = skipped.iter().map(|d| d.strip_prefix(root).unwrap_or(d).to_string_lossy().to_string()).collect(); let b = build::apply(&mut g, &src, root, choice); (src, g, b, noise)
}

const HELP: &str = "SCMT, smart code mapping tool: who calls what, and where is it (Rust, Python, C and C++ code, Markdown documents)

  scmt search WORDS...      find functions, types and document sections by meaning or keyword
  scmt callers NAME         who calls it; starts with INCOMPLETE if calls may be missing;
                            a name of several functions gives their exact names to pick from
  scmt callees NAME         what it calls
  scmt show NAME            its source code
  scmt outline FILE         the functions and types of a file
  scmt impact NAME          everything that reaches it, by level (--depth N, default 3)
  scmt path FROM TO         one chain of calls; '*_IRQHandler' as FROM asks for every interrupt
  scmt mcp                  serve the same as tools over MCP (stdio)

NAME: parse, Reader::parse, src/reader.rs::parse       Options: --limit N, --json (callers, impact, path), --root DIR,
--vendor (read STM32/ESP32 library folders too; they are skipped otherwise, like anything in .gitignore or .scmtignore),
--build NAME (C/C++: the build configuration to follow; default: $SCMT_BUILD, else Debug; none = read every #if branch)";

fn main() {
    let mut a: Vec<String> = std::env::args().skip(1).collect(); let mut take = |f: &str| a.iter().position(|x| x == f).map(|i| { a.remove(i); if i < a.len() { a.remove(i) } else { String::new() } });
    let root = take("--root").map(Into::into).unwrap_or_else(|| std::env::current_dir().unwrap()); let limit = take("--limit").and_then(|x| x.parse().ok()); let depth = take("--depth"); let choice = take("--build").unwrap_or_else(answer::choice);
    let vendor = a.iter().position(|x| x == "--vendor").map(|i| a.remove(i)).is_some(); let json = a.iter().position(|x| x == "--json").map(|i| a.remove(i)).is_some();
    // deep expressions need a deep stack
    let r = std::thread::Builder::new().stack_size(256 << 20).spawn(move || {
        let cmd = a.first().map_or("", |x| x.as_str()); let arg = a.get(1..).unwrap_or_default().join(" ");
        if cmd == "mcp" { mcp::serve(root); return 0 }
        if !matches!(cmd, "search" | "callers" | "callees" | "show" | "outline" | "impact" | "path" | "dump" | "batch") || (arg.is_empty() && !matches!(cmd, "dump" | "batch")) { println!("{HELP}"); return 2 }
        let p = answer::Project::load(&root, vendor, &choice);
        if cmd == "batch" {
            // for the benchmark: one function name per line in, [json, text] per line out
            for n in std::io::stdin().lines().map_while(Result::ok) {
                if let Some(n) = n.strip_prefix("impact ") { println!("{}", p.impact_json(n)); continue } if let Some((a, b)) = n.strip_prefix("path ").and_then(|n| n.split_once(' ')) { println!("{}", p.path_json(a, b)); continue }
                println!("{}", serde_json::json!([p.callers_json(&n, 1000), p.ask("callers", &n, limit)])) }
        } else if cmd == "dump" { println!("{}", p.dump()) } else if json && cmd == "impact" { println!("{}", p.impact_json(&arg)) } else if json && cmd == "path" { let (a, b) = arg.split_once(' ').unwrap_or((&arg, "")); println!("{}", p.path_json(a, b)) }
        else if json { println!("{}", p.callers_json(&arg, limit.unwrap_or(1000))) } else if let Some(d) = depth && cmd == "impact" { println!("{}", p.ask(cmd, &format!("{arg} {d}"), limit)) } else { println!("{}", p.ask(cmd, &arg, limit)) } 0
    }).unwrap().join();
    std::process::exit(r.unwrap_or(1));
}

#[cfg(test)]
mod tests {
    use crate::answer::Project;
    fn project(name: &str, files: &[(&str, &str)]) -> Project {
        let d = std::env::temp_dir().join(format!("scmt-test-{}-{name}", std::process::id()));
        for (p, t) in files { let f = d.join(p); std::fs::create_dir_all(f.parent().unwrap()).unwrap(); std::fs::write(f, t).unwrap(); } Project::load(&d, false, "Debug")
    }
    fn callers(p: &Project, s: &str) -> Vec<String> { let v = p.callers_json(s, 99); let mut r: Vec<String> = v["callers"].as_array().unwrap().iter().map(|c| c["name"].as_str().unwrap().to_string()).collect(); r.sort(); r }

    #[test] fn a_private_function_is_not_called_from_other_modules() {
        let used = "fn f() { let q = other::thing(); q.go(1) }\nstruct B; impl B { fn go(&self, x: u8) {} }\n"; let rule = "macro_rules! m { ($x:expr) => { $x.go(1) } }\n";
        let first = |def: &str, root: &str, other: &str| { let p = project("private", &[("src/lib.rs", root), ("src/a.rs", def), ("src/a/below.rs", used), ("src/b.rs", other)]); let s = p.ask("callers", "src/a.rs::go", None); (s.contains("src/a/below.rs:1"), s.contains("src/b.rs:1"), s) };
        let (root, own) = ("mod a; mod b;\n", "mod below;\npub struct A;\nimpl A { fn go(&self, x: u8) {} }\n");
        let (below, other, s) = first(own, root, used); assert!(below && !other, "{s}");
        // public, or of a trait: may be called from anywhere
        for def in [own.replace("fn go", "pub fn go"), own.replace("fn go", "pub(crate) fn go"), "mod below;\npub struct A; pub trait T { fn go(&self, x: u8); }\nimpl T for A { fn go(&self, x: u8) {} }\n".to_string()] { let (_, other, s) = first(&def, root, used); assert!(other, "{def}: {s}"); }
        // a macro may be used where the function is visible, and files can be moved in the module tree
        assert!(first(own, root, rule).1); assert!(first(&own.replace("mod below;", "mod below;\n#[path = \"b.rs\"] mod c;"), root, used).1); assert!(first(&own.replace("mod below;", "mod below; mod b;"), root, used).1);
        // the root file reaches everything
        let p = project("private_root", &[("src/lib.rs", "mod b;\npub struct A;\nimpl A { fn go(&self, x: u8) {} }\n"), ("src/b.rs", used)]); assert!(p.ask("callers", "src/lib.rs::go", None).contains("src/b.rs:1"));
    }
    #[test] fn a_name_of_several_functions_gives_a_choice() {
        let p = project("choice", &[("src/a.rs", "pub struct A; pub struct B;\nimpl A { pub fn go(&self) {} }\nimpl B { pub fn go(&self) {} }\nfn one(a: A) { a.go() }\nfn two(a: A, b: B) { a.go(); b.go() }\n"), ("src/b.rs", "pub fn go() {}\nfn three() { go() }\npub fn only() {}\nfn four() { only() }\n"), ("src/lib.rs", "mod a; mod b;\n")]);
        let s = p.ask("callers", "go", None); assert!(s.starts_with("3 different functions are called `go`"), "{s}");
        assert!(s.contains("  src/a.rs::A::go — 2 callers\n") && s.contains("  src/a.rs::B::go — 1 caller\n") && s.contains("  src/b.rs::go — 1 caller\n"), "{s}");
        assert_eq!(s.lines().count(), 4, "{s}");
        // each name on offer leads to one function and its callers
        for (n, c) in [("src/a.rs::A::go", "2 callers"), ("src/a.rs::B::go", "1 caller\n"), ("src/b.rs::go", "1 caller\n")] { let s = p.ask("callers", n, None); assert!(s.contains(c) && s.matches(" — ").count() == 1, "{n}: {s}"); }
        assert!(p.ask("callers", "only", None).contains("four")); assert!(p.ask("callers", "go", Some(1)).contains("2 more, raise limit"));
    }
    #[test] fn same_name_in_two_languages_and_std() {
        let p = project("lang", &[("x/Cargo.toml", "[package]\nname = \"x\""), ("x/src/lib.rs", "mod py;\nfn a(v: f64) -> f64 { py::round(v, 1) }\nfn b(v: f64) -> f64 { v.round() }\n"), ("x/src/py.rs", "pub fn round(x: f64, n: usize) -> f64 { x }\n"), ("t.py", "def c(v):\n    return round(v)\n")]);
        assert_eq!(callers(&p, "round"), ["a"]);
    }
    #[test] fn crate_below_the_root_and_calls_in_macros() {
        let p = project("macro", &[("deep/er/src/main.rs", "mod py;\nuse crate::py::strip;\nfn a() { println!(\"{}\", strip(\"x\")); }\nfn b() -> bool { matches!(Some(py::strip(\"y\")), Some(s) if !s.is_empty()) }\nfn main() { a(); b(); }\n"), ("deep/er/src/py.rs", "pub fn strip(s: &str) -> &str { s }\n")]);
        assert_eq!(callers(&p, "strip"), ["a", "b"]);
    }
    #[test] fn the_receiver_type_decides() {
        let p = project("types", &[("src/lib.rs", "struct A { b: B }\nstruct B;\nimpl A { fn go(&self) {} fn b(&self) -> &B { &self.b } }\nimpl B { fn go(&self) {} }\nfn x(a: &A) { a.go() }\nfn y(a: &A) { a.b().go() }\nfn z(v: Vec<B>) { v.iter().for_each(|b| b.go()); }\nfn w(v: Option<A>) { if let Some(a) = v { a.b.go() } }\n")]);
        assert_eq!(callers(&p, "A::go"), ["x"]); assert_eq!(callers(&p, "B::go"), ["w", "y", "z"]);
    }
    #[test] fn unknown_receivers_are_reported_not_dropped() {
        let p = project("open", &[("src/lib.rs", "struct A; struct B;\nimpl A { fn go(&self) {} }\nimpl B { fn go(&self) {} }\nfn x() { let q = other::thing(); q.go() }\n")]);
        assert!(callers(&p, "A::go").is_empty()); assert!(p.callers_json("A::go", 9)["warning"].is_string()); assert!(p.ask("callers", "A::go", None).contains("INCOMPLETE"));
    }
    #[test] fn python_methods_inheritance_and_packages() {
        let p = project("py", &[("pkg/__init__.py", "from .core import Base\n"), ("pkg/core.py", "class Base:\n    def run(self):\n        return self.step()\n    def step(self):\n        pass\nclass Sub(Base):\n    def __init__(self, other: 'Base'):\n        self.other = other\n    def again(self):\n        self.other.run()\n        super().step()\n"), ("use.py", "from pkg import Base\ndef main():\n    b = Base()\n    b.run()\n    open('x').read()\ndef read():\n    pass\n")]);
        assert_eq!(callers(&p, "Base.run"), ["again", "main"]); assert_eq!(callers(&p, "step"), ["again", "run"]); assert!(callers(&p, "read").is_empty());
    }
    #[test] fn code_that_refers_to_itself_ends() {
        let p = project("loop", &[("a.py", "def f(x):\n    for i in x:\n        x = (x, (x, i))\n    return f(x)\nclass C:\n    int: 'int' = 1\n    y: y\n    def g(self, y: y, z: 'z'):\n        z = z.a(y.b(z))\n        return self.y.g(y, z)\n"), ("src/lib.rs", "struct A; type T = <T as I>::O;\nimpl std::ops::Deref for A { type Target = A; fn deref(&self) -> &A { self } }\nimpl IntoIterator for A { type Item = A; type IntoIter = A; fn into_iter(self) -> A { self } }\nfn x(a: A, t: T) { for b in a { b.c.d(); } t.e() }\n")]);
        assert_eq!(callers(&p, "f"), ["f"]);
    }
    #[test] fn a_trait_function_also_lists_calls_to_its_implementations() {
        let p = project("trait", &[("src/lib.rs", "trait P { fn at(&self) {} fn size() -> u8 { 1 } }\nstruct A; struct B;\nimpl P for A { fn at(&self) {} }\nimpl P for B { fn at(&self) {} }\nimpl P for u32 {}\nfn x(a: A) { a.at() }\nfn y<T: P>(t: T) { t.at() }\nfn z() { u32::size(); }\n")]);
        assert_eq!(callers(&p, "P::at"), ["x", "y"]); assert_eq!(callers(&p, "P::size"), ["z"]); assert!(p.ask("callers", "B::at", None).contains("1 more caller uses the trait function P::at"));
    }
    #[test] fn unexamined_code_is_listed_at_the_top_but_comments_are_not() {
        let many: String = (0..20).map(|i| format!("macro_rules! m{i} {{ () => {{ go(1) }} }}\n")).collect();
        let p = project("top", &[("src/lib.rs", &format!("fn go(x: u8) {{}}\n// go(2)\nfn a() {{ go(3); let s = \"go(4)\"; }}\n{many}"))]); let s = p.ask("callers", "go", None);
        assert_eq!(callers(&p, "go"), ["a"]); assert!(s.starts_with("INCOMPLETE: 20 more places"), "{s}"); assert!(s.contains("12 more; find them")); assert_eq!(s.lines().take_while(|l| !l.contains(" — 1 caller")).count(), 10); assert!(s.lines().next().unwrap().ends_with("UNVERIFIED: not confirmed as callers, don't list them unless you check the code:"));
        let p = project("calm", &[("src/lib.rs", "fn go(x: u8) {}\n// go(2)\nfn a() { go(3); }\n")]); assert!(!p.ask("callers", "go", None).contains("INCOMPLETE"));
    }
    #[test] fn locks_same_named_modules_and_decorators() {
        let p = project("small", &[("src/lib.rs", "mod tune;\nuse crate::tune::tune;\nuse std::sync::Mutex;\nuse std::cell::RefCell;\nstruct E; impl E { fn f(&self) {} }\nfn a(x: &Mutex<E>) { x.lock().unwrap().f(); tune(); }\nasync fn b(x: &Mutex<Raw, E>) { x.lock().await.f(); }\nfn c(x: &RefCell<E>) { x.borrow_mut().f(); }\n"), ("src/tune.rs", "pub fn tune() {}\n"), ("d.py", "def deco(n):\n    return n\n@deco(1)\ndef used():\n    pass\n")]);
        assert_eq!(callers(&p, "f"), ["a", "b", "c"]); assert_eq!(callers(&p, "tune"), ["a"]); assert_eq!(callers(&p, "deco"), ["used"]);
    }
    #[test] fn the_type_written_in_a_method_call_counts() {
        let p = project("turbo", &[("src/lib.rs", "struct S; trait F { fn mk() -> Self; }\nimpl S { fn read<T: F>(&self) -> Option<T> { None } }\nstruct C; impl C { fn on(&self) -> u8 { 1 } fn off(&self) {} }\nstruct D; impl D { fn off(&self) {} }\nfn a(s: S) -> Option<u8> { let c = s.read::<C>()?; Some(c.on()) }\nfn b(s: S) { let c = s.read().unwrap(); c.off(); }\n")]);
        assert_eq!(callers(&p, "on"), ["a"]); assert!(p.ask("callers", "C::off", None).starts_with("INCOMPLETE: 1 more place"));
    }
    #[test] fn missing_names_get_suggestions_and_documents_are_found() {
        let p = project("misc", &[("src/lib.rs", "/// Reads the voltage of the battery\nfn read_vbat() {}\nfn other() {}\n"), ("doc.md", "# Setup\ntext\n# Charging the battery\nplug it in\n")]);
        assert!(p.ask("callers", "read_vbta", None).contains("read_vbat")); let s = p.ask("search", "battery voltage", None); assert!(s.starts_with("src/lib.rs:2")); assert!(s.contains("doc.md:3 § Charging the battery"));
    }
    #[test] fn html_headings_split_documents() {
        let doc = "<h1 align=\"center\"><img src=\"x.png\"><code>tool</code> &amp; friends</h1>\nintro\n\n<h3 name=\"order\">\nHow do I sort\nthe results?\n</h3>\n\nUse the sort flag.\n\n```html\n<h2>Not a heading</h2>\n```\n\n    <h2>Nor this</h2>\n\n<H2>Colours</H2> on one line\ntext\n<h2><img src=\"y.png\"></h2>\n<h2>never closed\ntext\n\n## Plain\nend\n";
        let p = project("html", &[("faq.md", doc), ("a.py", "def unrelated():\n    pass\n")]); let o = p.ask("outline", "faq.md", None);
        for x in ["1", "4", "17", "23"] { assert!(o.lines().any(|l| l.trim_start().starts_with(x)), "{x}: {o}") }
        assert!(o.contains("tool & friends") && o.contains("How do I sort the results?") && o.contains("Colours") && o.contains("Plain"), "{o}");
        assert!(!o.contains("Not a heading") && !o.contains("Nor this") && !o.contains("never closed") && !o.contains('<'), "{o}");
        let s = p.ask("search", "sort the results", None); assert!(s.starts_with("faq.md:4 § tool & friends > How do I sort the results?\n    Use the sort flag."), "{s}");
        assert!(p.ask("search", "colours on one line", None).contains("on one line"));
    }
    #[test] fn outline_works_in_a_folder_with_only_documents() {
        let p = project("docs", &[("notes/setup.md", "# Setup\ntext\n## Wiring\nplug it in\n"), ("other.md", "# Other\n")]);
        let o = p.ask("outline", "setup.md", None); assert_eq!(o, "notes/setup.md\n    1  Setup\n    3  Wiring");
        assert!(p.ask("outline", "gone.md", None).starts_with("No Rust, Python, C or document file `gone.md`."));
        for c in ["callers", "callees", "show", "impact", "path"] { assert!(p.ask(c, "Setup", None).starts_with("No Rust, Python, C or C++ files here"), "{c}"); }
        assert!(project("nothing", &[("x.bin", "")]).ask("outline", "x.bin", None).starts_with("No Rust, Python, C or C++ files here"));
    }
    #[test] fn c_static_macros_and_preprocessor_branches() {
        let p = project("c1", &[("a.c", "#include \"m.h\"\nstatic int go(void) { return 1; }\nvoid a(void) { go(); }\nvoid viamacro(void) { CALL(); }\n#ifdef FAST\nvoid f(void) { go(); }\n#endif\n#if X\nvoid split(int a) {\n#else\nvoid split(void) {\n#endif\n  go();\n}\n"), ("b.c", "static int go(void) { return 2; }\nvoid b(void) { go(); }\n"), ("m.h", "void target(void);\n#define CALL() target()\n"), ("t.c", "void target(void) {}\n")]);
        assert_eq!(callers(&p, "a.c::go"), ["a", "f", "split"]); assert_eq!(callers(&p, "b.c::go"), ["b"]);
        assert!(p.ask("callers", "a.c::go", None).contains("[only if FAST is defined]")); assert!(p.ask("callers", "target", None).contains("CALL"));
    }
    #[test] fn c_picture_data_is_not_parsed_and_lines_stay_right() {
        let rows = "  0xff, 0x00, 12, -3,\n".repeat(400); let p = project("c5", &[("a.c", &format!("void go(void) {{}}\nconst int pic[] = {{\n{rows}}};\nvoid a(void) {{ go(); }}\nconst int two[] = {{\n{rows}  1 }};\nvoid b(void) {{\n  go();\n}}\n"))]);
        assert_eq!(callers(&p, "go"), ["a", "b"]); let s = p.ask("callers", "go", None); assert!(s.contains("a.c:404 a") && s.contains("a.c:808 b") && !s.contains("INCOMPLETE"), "{s}");
    }
    #[test] fn c_callbacks_and_unknown_functions() {
        let p = project("c2", &[("a.c", "void task(void *p) {}\nvoid start(void) { xTaskCreate(task, \"t\", 100, 0, 1, 0); }\n")]);
        let s = p.ask("callers", "task", None); assert!(s.contains("0 callers") && s.contains("passed on or mentioned") && s.contains("start"), "{s}");
        let s = p.ask("callers", "xTaskCreate", None); assert!(s.contains("not defined in the code that was read") && s.contains("start"), "{s}");
    }
    #[test] fn vendor_code_is_skipped_but_reported() {
        let files = [("Core/main.c", "void HAL_MspInit(void) {}\nint main(void) { HAL_Init(); }\n"), ("Drivers/STM32L4xx_HAL_Driver/Src/hal.c", "void HAL_Init(void) { HAL_MspInit(); }\n"), ("Core/startup.s", "  bl main\n")]; let p = project("c3", &files);
        let s = p.ask("callers", "HAL_MspInit", None); assert!(s.starts_with("INCOMPLETE") && s.contains("hal.c:1"), "{s}");
        let s = p.ask("callers", "main", None); assert!(s.starts_with("INCOMPLETE") && s.contains("startup.s:1"), "{s}");
        assert!(p.ask("callers", "HAL_Init", None).contains("Vendor folders not read: Drivers/STM32L4xx_HAL_Driver"));
    }
    #[test] fn cpp_receivers_overloads_and_two_globals_of_one_name() {
        let p = project("c4", &[("w.h", "class Web { public: void send(int a); void send(int a, int b); };\nclass Sock { public: void send(int a); };\n"), ("w.cpp", "#include \"w.h\"\nvoid Web::send(int a) {}\nvoid Web::send(int a, int b) {}\nvoid Sock::send(int a) {}\n"), ("one.ino", "#include \"w.h\"\nWeb server;\nvoid one() { server.send(1); }\nvoid both() { server.send(1, 2); }\n"), ("two.ino", "#include \"w.h\"\nSock server;\nvoid two() { server.send(1); }\n")]);
        assert_eq!(callers(&p, "Sock::send"), ["two"]); let s = p.ask("callers", "w.cpp::Web::send", None); assert!(s.contains("one") && s.contains("both") && !s.contains(" two"), "{s}");
    }
    #[test] fn the_build_settings_decide_between_branches() {
        let code = "#include \"conf.h\"\nvoid go(void) {}\nvoid old(void) {}\n#ifdef FAST\nvoid a(void) { go(); }\n#else\nvoid b(void) { go(); }\n#endif\n#if LEVEL > 2 && !defined(OFF)\nvoid c(void) { go(); }\n#endif\n#define old(...) go()\nvoid d(void) { old(1); CHECK(go()); }\n#if UNKNOWN_FN(3)\nvoid e(void) { go(); }\n#endif\n";
        let conf = "#define LEVEL 3\n#ifdef FULL\n#define CHECK(x) (x)\n#else\n#define CHECK(x) ((void)0)\n#endif\n";
        let mk = |f: &str| format!("C_SRCS += \\\n../Src/m.c \n\nSrc/%.o: ../Src/%.c Src/subdir.mk\n\tarm-none-eabi-gcc \"$<\" -std=gnu11 {f} -c -I../Inc -O0 -o \"$@\"\n");
        let base = [("Src/m.c", code), ("Inc/conf.h", conf)];
        let none = project("b0", &base); assert_eq!(callers(&none, "Src/m.c::go"), ["a", "b", "c", "d", "e", "old"]);
        let (dbg, rel) = (mk("-DFAST"), mk("-DOFF")); let mut f = base.to_vec(); f.push(("Debug/Src/subdir.mk", &dbg)); f.push(("Release/Src/subdir.mk", &rel)); f.push(("Debug/makefile", "")); f.push(("Release/makefile", "")); let p = project("b1", &f);
        assert_eq!(callers(&p, "Src/m.c::go"), ["a", "c", "e", "old"]); let s = p.ask("callers", "Src/m.c::go", None); assert!(s.contains("not in your build (Debug") && s.contains("m.c:7 b"), "{s}");
        let d = std::env::temp_dir().join(format!("scmt-test-{}-b1", std::process::id()));
        assert_eq!(callers(&Project::load(&d, false, "Release"), "Src/m.c::go"), ["b", "e", "old"]); assert_eq!(callers(&Project::load(&d, false, "none"), "Src/m.c::go"), callers(&none, "Src/m.c::go"));
        let cc = format!("[{{\"directory\": \"{0}\", \"command\": \"gcc -DFAST -IInc -c Src/m.c\", \"file\": \"Src/m.c\"}}]", std::env::temp_dir().join(format!("scmt-test-{}-b2", std::process::id())).display()); let mut f = base.to_vec(); f.push(("build/compile_commands.json", &cc));
        assert_eq!(callers(&project("b2", &f), "Src/m.c::go"), ["a", "c", "e", "old"]);
        let conf = |n: &str, d: &str| format!("<cconfiguration id=\"x\"><storageModule id=\"x\" name=\"{n}\"><option superClass=\"c.compiler.option.definedsymbols\" valueType=\"definedSymbols\"><listOptionValue builtIn=\"false\" value=\"{d}\"/></option><option superClass=\"c.compiler.option.includepaths\" valueType=\"includePath\"><listOptionValue builtIn=\"false\" value=\"../Inc\"/></option></storageModule></cconfiguration>");
        let x = conf("Debug", "FAST") + &conf("Release", "OFF"); let mut f = base.to_vec(); f.push((".cproject", &x)); assert_eq!(callers(&project("b3", &f), "Src/m.c::go"), ["a", "c", "e", "old"]);
    }
    #[test] fn impact_and_path_follow_several_calls() {
        let p = project("levels", &[("main.c", "#include \"a.h\"\n#define TWICE(x) (low(x) + low(x))\nstatic int low(int x) { return x; }\nint mid(void) { return TWICE(2); }\nint top(void) { return mid(); }\nvoid tick(void) { top(); HAL_Delay(1); }\nint main(void) { start(tick); return 0; }\nvoid TIM2_IRQHandler(void) { top(); }\nvoid EXTI0_IRQHandler(void) { }\n")]);
        let r = p.impact_json("low"); let l: Vec<(String, u64)> = r["reached_by"].as_array().unwrap().iter().map(|x| (x["name"].as_str().unwrap().into(), x["level"].as_u64().unwrap())).collect();
        for x in [("mid", 1), ("top", 2), ("tick", 3), ("TIM2_IRQHandler", 3)] { assert!(l.contains(&(x.0.into(), x.1)), "{x:?} {l:?}") } assert_eq!(l.len(), 4);
        let t = p.ask("impact", "low 1", None); assert!(t.contains("raise depth") && t.contains("tick at main.c:7 in main"), "{t}");
        let t = p.ask("path", "*_IRQHandler low", None); assert!(t.contains("1 of 2 functions") && t.contains("top calls at main.c:5"), "{t}");
        let t = p.ask("path", "main low", None); assert!(t.contains("Only through a function that is passed on") && t.contains("main passes on at main.c:7"), "{t}");
        let t = p.ask("path", "tick HAL_Delay", None); assert!(t.contains("tick calls at main.c:6"), "{t}"); assert!(p.ask("impact", "HAL_Delay", None).contains("1 function reaches it"));
        assert!(p.ask("path", "low main", None).contains("No chain")); assert!(p.ask("path", "low", None).contains("needs two names"));
        let p = project("levels_rs", &[("src/lib.rs", "trait Run { fn go(&self); }\nstruct A;\nimpl Run for A { fn go(&self) { deep() } }\nfn deep() {}\nfn all(v: &[Box<dyn Run>]) { for r in v { r.go() } }\npub fn begin(v: &[Box<dyn Run>]) { all(v) }\n"), ("Cargo.toml", "[package]\nname = \"x\"\n")]);
        let r = p.impact_json("deep"); let l: Vec<&str> = r["reached_by"].as_array().unwrap().iter().map(|x| x["name"].as_str().unwrap()).collect(); assert_eq!(l, ["go", "all", "begin"]); assert!(p.ask("path", "begin deep", None).contains("through the trait"));
    }
    #[test] fn cpp_macros_and_templates() {
        let p = project("cpp_macros", &[("x.h", "#define API\n#define NS_BEGIN namespace lib { namespace impl {\n#define NS_END } }\n#define TEST(n, x) void n()\n#define CHECK(x) if (!(x)) fail()\n#define TRY(x) x\nvoid fail();\n"),
            ("x.cpp", "#include \"x.h\"\nNS_BEGIN\nAPI int low(int x) { return x; }\nclass LIB_EXPORT Node { public: int size() { return low(1); } Node* next() { return this; } };\nstruct Wide { static int high(int x) { return x; } };\nstruct It { Node* operator->() { return n; } Node* n; };\ntemplate <typename T> int each(T t) { return T::high(1); }\nNS_END\nusing namespace lib::impl;\nint walk(It it, bool b, Node* a, Node* c) { (b ? a : c)->next(); return it->size(); }\n"),
            ("t.cpp", "#include \"x.h\"\nTEST(first, \"a\\\")b\")\n{\n  Node n;\n  CHECK(n.size());\n  TRY(for (int i = 0; i < 3; ++i) n.next());\n}\nTEST(second, 1 + 2) { low(2); }\n")]);
        assert_eq!(callers(&p, "low"), ["TEST(second, 1 + 2)", "size"]); assert_eq!(callers(&p, "Node::size"), ["TEST(first, \"a\\\")b\")", "walk"]); assert_eq!(callers(&p, "next"), ["TEST(first, \"a\\\")b\")", "walk"]);
        assert!(p.ask("callers", "lib::impl::low", None).contains("2 callers")); assert!(p.ask("callers", "high", None).starts_with("INCOMPLETE"));
    }
    #[test] fn cpp_calls_that_go_through_macros() {
        let p = project("cpp_through", &[("x.hpp", "struct Row { template <class T> T get_as(int n) const { return T(n); } char operator[](int i); int len() { return 1; } };\nstruct Bench { Bench* Arg(int x) { return this; } Bench* Unit(int x) { return this; } };\nBench* reg(int x) { return 0; }\nvoid say(int x) {}\nvoid parse_int_hex(int x) {}\nvoid run_it(int x) {}\n#define LOG(x) say(x)\n#define CHECK(x) if (!(x)) LOG(1)\n#define CHECK_EQ(a, b) CHECK((a) == (b))\n#define VIA_(e, fn, t) (e).fn<t>(1)\n#define VIA(e, t) VIA_(e, get_as, t)\n#define CAPTURE(func, ...) static int x_##func = go([](int s) { func(s, __VA_ARGS__); })\n#define PARSE(name) void both_##name() { parse_##name##_hex(1); }\n#define BENCH(n) static Bench* b_##n = reg(1)\n#define MAKES(t) struct C_##t { bool ready(int x) { return true; } }\nbool ready(int x) { return 1; }\n"),
            ("x.cpp", "#include \"x.hpp\"\nvoid one() { CHECK_EQ(1, 2); }\nvoid two(Row r) { VIA(r, int); }\nvoid three(Row* rows) { rows[1].len(); }\nCAPTURE(run_it, 3);\nPARSE(int)\nBENCH(q)\n    ->Arg(1)\n    ->Unit(2);\nMAKES(int);\n")]);
        let say = p.ask("callers", "say", None); assert!(say.contains("1 more through LOG, CHECK, CHECK_EQ:\n  x.cpp: one:2"), "{say}"); assert!(!say.starts_with("INCOMPLETE"), "{say}");
        assert_eq!(p.callers_json("say", 40)["through"][0]["name"], "one"); assert!(callers(&p, "get_as").contains(&"two".to_string())); assert_eq!(callers(&p, "len"), ["three"]);
        assert!(p.ask("callers", "run_it", None).contains("x.cpp:5 (top level")); assert!(p.ask("callers", "parse_int_hex", None).contains("x.cpp:6")); assert!(p.ask("callers", "Bench::Arg", None).contains("x.cpp:8")); assert!(p.ask("callers", "Bench::Unit", None).contains("x.cpp:9"));
        assert!(!callers(&p, "ready").contains(&"MAKES".to_string()));
        // a place that may use the macro makes the answer for the function incomplete too
        let p = project("cpp_through_gap", &[("x.hpp", "void say(int x) {}\n#define LOG(x) say(x)\n"), ("x.cpp", "#include \"x.hpp\"\nvoid a() { LOG(1); }\n}}} ((\n  z LOG(2);\n")]); assert!(p.ask("callers", "say", None).starts_with("INCOMPLETE"), "{}", p.ask("callers", "say", None));
    }
    #[test] fn cpp_fixtures_namespaces_and_unknown_types() {
        let h = "#define GUARD(x) ATTR(guarded_by(x))\n#ifdef __clang__\n#define ATTR(x) __attribute__((x))\n#else\n#define ATTR(x)\n#endif\nnamespace lib {\nstruct Lock { void take(); };\nstruct Name { const char* c_str() const { return 0; } template <class T> T as() const { return T(); } bool ok() const { return true; } operator bool() const; };\nstruct Fix : public Base { int help(int x) { return x; } Lock* const mu GUARD(x_); int x_; void both() { mu->take(); } };\nint make(int x) { return x; }\nnamespace in { struct Pat { bool hit() { return true; } }; Pat tab() { return Pat(); } int make(int x) { return x; } int deep() { return make(1); } }\n}\n";
        let p = project("cpp_fixtures", &[("x.h", h), ("x.cpp", "#include \"x.h\"\nnamespace lib {\nvoid Lock::take() {}\nName::operator bool() const { return ok(); }\n}\n"),
            ("t.cpp", "#include \"x.h\"\nusing namespace lib;\nTEST_F(Fix, a) { help(1); }\nTEST_CASE_METHOD(Fix, \"b, (c)\", \"[x]\") { SECTION(\"s\") { REQUIRE(help(2) == 2); } }\nBENCHMARK_F(Fix, d)(State& s) { for (auto _ : s) help(3); }\nTEST(Fix, e) { help(4); }\nvoid use(Name n) { n.as<int>(); make(1); in::tab().hit(); }\nvoid far(std::ostringstream o) { other(o).c_str(); }\nvoid each(iterator i) { i->hit(); }\n")]);
        assert_eq!(callers(&p, "help"), ["BENCHMARK_F(Fix, d)", "TEST_CASE_METHOD(Fix, \"b, (c)\", \"[x]\")", "TEST_F(Fix, a)"]); assert_eq!(callers(&p, "take"), ["both"]); assert_eq!(callers(&p, "as"), ["use"]); assert_eq!(callers(&p, "ok"), ["operator bool"]);
        assert_eq!(callers(&p, "in::make"), ["deep"]); assert_eq!(callers(&p, "hit"), ["use"]); assert!(p.ask("callers", "hit", None).starts_with("INCOMPLETE")); assert!(callers(&p, "c_str").is_empty()); assert!(p.ask("callers", "c_str", None).starts_with("INCOMPLETE"));
    }
    #[test] fn types_worked_out_in_round_5() {
        let p = project("round5", &[("Cargo.toml", "[package]\nname = \"m\"\n"), ("src/lib.rs", "use std::sync::Arc;\nmacro_rules! ext { ($t:ty) => { impl<W: std::io::Read + ?Sized> Be<$t> for W { fn read_be(&mut self) -> $t { 0 } } } }\npub trait Be<T> { fn read_be(&mut self) -> T; }\next!(u8);\nfn mac(d: &[u8]) { let mut b = &d[..]; let _x: u8 = b.read_be(); }\n\
pub trait D { fn go(&self); }\npub trait H { fn go(&self); }\nimpl<F: Fn()> D for F { fn go(&self) {} }\nimpl<F: Fn()> H for F { fn go(&self) {} }\nfn arc(h: Option<Arc<dyn H + Send + Sync>>) { if let Some(x) = h { x.go(); } }\nfn paren(d: Option<&(dyn D + Send)>) { if let Some(x) = d { x.go(); } }\n\
pub struct E;\nimpl ser::Error for E { fn custom(m: &str) -> Self { E } }\nfn made() -> E { ser::Error::custom(\"x\") }\npub struct B;\nimpl B { fn done(&mut self) {} fn end(self) { let mut t = std::mem::ManuallyDrop::new(self); t.done() } }\n")]);
        assert_eq!(callers(&p, "read_be"), ["mac"]); assert_eq!(callers(&p, "H::go"), ["arc"]); assert_eq!(callers(&p, "D::go"), ["paren"]); assert_eq!(callers(&p, "done"), ["end"]); assert!(p.ask("callers", "custom", None).starts_with("INCOMPLETE"));
        let p = project("round5py", &[("a.py", "class A(str):\n    def __new__(cls, v):\n        u = str.__new__(cls, v)\n        u.setup()\n        return u\n    def setup(self): pass\n    def items(self): pass\n    def __eq__(self, o: object):\n        if not isinstance(o, A):\n            return False\n        return o.items()\n    def __repr__(self): return object.__repr__(self)\n")]);
        assert_eq!(callers(&p, "setup"), ["__new__"]); assert_eq!(callers(&p, "items"), ["__eq__"]); assert!(callers(&p, "__repr__").is_empty());
    }
    #[test] fn items_inside_a_macro_block_are_read() {
        let p = project("macro_items", &[("Cargo.toml", "[package]\nname = \"m\"\n"), ("src/lib.rs", "macro_rules! cfg_rt { ($($i:item)*) => { $( #[cfg(feature = \"rt\")] $i )* } }\nmod raw;\ncfg_rt! {\n    use crate::raw::Raw;\n    /// Waits.\n    pub struct Join<T> { raw: Raw, p: std::marker::PhantomData<T> }\n    cfg_rt! { pub fn deep(r: &Raw) { r.state(); } }\n}\nimpl<T> Join<T> { fn done(&self) -> bool { self.raw.state() } }\nodd! { struct Not: u8 { const A = 1; } }\nfn after(r: &raw::Raw) { r.state(); }\n"),
            ("src/raw.rs", "pub struct Raw;\nimpl Raw { pub fn state(&self) -> bool { true } }\npub struct Other;\nimpl Other { pub fn state(&self) -> bool { false } }\n")]);
        assert_eq!(callers(&p, "Raw::state"), ["after", "deep", "done"]); assert!(callers(&p, "Other::state").is_empty()); assert!(!p.ask("callers", "Raw::state", None).contains("INCOMPLETE"));
        assert!(p.ask("outline", "src/lib.rs", None).contains("  7  "));
    }
    #[test] fn a_call_counts_for_every_cfg_version() {
        let p = project("versions", &[("Cargo.toml", "[package]\nname = \"m\"\n"), ("src/lib.rs", "pub struct A;\nimpl A { pub fn hit(&self) {} }\npub struct B;\nimpl B { pub fn hit(&self) {} }\n#[cfg(unix)] fn free() -> A { A }\n#[cfg(not(unix))] fn free() -> B { B }\nfn u1() { free(); }\nfn u5() { free().hit(); }\n\
#[cfg(unix)] pub struct S { x: A, y: A }\n#[cfg(not(unix))] pub struct S { x: B, y: A }\n#[cfg(unix)] impl S { fn new() -> S { loop {} } fn go(&self) { self.x.hit(); } fn on(&self) { self.go() } }\n#[cfg(not(unix))] impl S { fn new() -> S { loop {} } fn go(&self) {} fn two(&self) { self.y.hit() } }\nfn u2(s: &S) { s.go(); }\nfn u3() { let s = S::new(); s.go(); }\n\
#[cfg(unix)] pub enum T { V(A) }\n#[cfg(unix)] impl T { fn run(&self) {} }\n#[cfg(not(unix))] type T = R;\npub struct R;\nimpl R { fn run(&self) {} fn more(&self) {} }\nfn u4(t: &T) { t.run(); t.more(); }\nfn u6(r: &R) { r.run(); }\n\
fn l1() { struct L; impl L { fn loc(&self) {} } L.loc(); }\n")]);
        let of = |line: usize, name: &str| { let mut v: Vec<String> = p.g.edges.iter().filter(|e| p.g.funcs[e.to].name == name && p.g.funcs[e.to].line == line).filter_map(|e| e.from.map(|f| p.g.funcs[f].name.clone())).collect(); v.sort(); v.dedup(); v };
        assert_eq!(of(5, "free"), ["u1", "u5"]); assert_eq!(of(6, "free"), ["u1", "u5"]); assert_eq!(of(11, "new"), ["u3"]); assert_eq!(of(12, "new"), ["u3"]);
        assert_eq!(of(11, "go"), ["on", "u2", "u3"]); assert_eq!(of(12, "go"), ["u2", "u3"]);
        // the versions of `S.x` and of what `free` gives differ: not known, and said so
        assert_eq!(of(2, "hit"), ["two"]); assert!(of(4, "hit").is_empty()); assert!(p.ask("callers", "B::hit", None).starts_with("INCOMPLETE: 2 more"));
        assert_eq!(callers(&p, "T::run"), ["u4"]); assert_eq!(callers(&p, "R::run"), ["u4", "u6"]); assert_eq!(callers(&p, "more"), ["u4"]);
    }
    #[test] fn reading_again_is_like_reading_for_the_first_time() {
        let p = project("again", &[("a.cpp", "#include \"o.h\"\nOPEN\nvoid f() { g(); }\nCLOSE\n"), ("o.h", "#define OPEN int x;\n#define CLOSE\nvoid g();\n"), ("b.rs", "fn one() { two() }\nfn two() {}\n"), ("c.py", "def u(): pass\n")]);
        let d = std::env::temp_dir().join(format!("scmt-test-{}-again", std::process::id()));
        let same = |p: &Project, names: &[&str]| { let new = Project::load(&d, false, "Debug"); for n in names { for c in ["callers", "callees", "show"] { assert_eq!(p.ask(c, n, None), new.ask(c, n, None), "{c} {n}"); } } };
        // the header changes how a.cpp, itself unchanged, is parsed
        std::fs::write(d.join("o.h"), "#define OPEN namespace n {\n#define CLOSE }\nvoid g();\n").unwrap(); std::fs::write(d.join("b.rs"), "fn zero() {}\nfn one() { two(); two() }\nfn two() { zero() }\n").unwrap();
        let p = Project::again(Some(p), &d, false, "Debug"); same(&p, &["n::f", "f", "g", "one", "two", "zero", "u"]); assert_eq!(callers(&p, "zero"), ["two"]); assert!(p.ask("show", "f", None).contains("n::f"));
        std::fs::remove_file(d.join("b.rs")).unwrap(); std::fs::write(d.join("a.py"), "from c import u\ndef w(): u()\n").unwrap();
        let p = Project::again(Some(p), &d, false, "Debug"); same(&p, &["n::f", "g", "two", "u", "w"]); assert_eq!(callers(&p, "u"), ["w"]);
    }
    #[test] fn list_files_shows_what_is_there_and_callers_say_when_there_are_no_tests() {
        let p = project("files", &[("src/a.rs", "fn go() {}\nfn a() { go() }\n"), ("data/x.txt", "x"), (".gitignore", "secret.txt\n"), ("secret.txt", "s")]);
        assert!(p.ask("callers", "go", None).contains("no test folders or test files"));
        let d = std::env::temp_dir().join(format!("scmt-test-{}-files", std::process::id()));
        assert_eq!(crate::mcp::files(&d, "", 150), "data/x.txt\nsrc/a.rs"); assert_eq!(crate::mcp::files(&d, "src/", 150), "src/a.rs");
        assert!(crate::mcp::files(&d, "..", 150).starts_with("No files under")); assert!(crate::mcp::files(&d, "/etc", 150).starts_with("No files under"));
        let long = crate::mcp::files(&d, "", 1); assert!(long.starts_with("2 files.") && long.contains("src/ (1 files)"), "{long}");
        let p = project("tested", &[("src/a.rs", "fn go() {}\nfn a() { go() }\n"), ("tests/t.rs", "fn t() {}\n")]); assert!(!p.ask("callers", "go", None).contains("no test folders"));
    }
    #[test] fn tool_descriptions_stay_small() { let n = crate::mcp::tools().to_string().len() / 4; assert!(n < 1000, "{n} tokens"); println!("{n}"); }
}
