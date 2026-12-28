//! Turns the graph into short answers. Every answer says what it does not know.
use crate::graph::*;
use crate::search::{Entry, Model, rank};
use serde_json::{Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::Path;

pub struct Project { pub src: Vec<Source>, pub g: Graph, parts: Vec<Part>, root: std::path::PathBuf, pub build: Option<crate::build::Build>, noise: crate::c::Noise }
/// A section of a document.
struct Part { file: usize, line: usize, title: String, text: String }

pub fn is_test(p: &str) -> bool { p.split('/').any(|x| matches!(x, "tests" | "test" | "benches" | "examples" | "testing") || x.starts_with("test_") || x.ends_with("_test.py") || x == "tests.rs") }

/// Search shows this many sections of documents, the first FULL of them with their best line.
const PLACES: usize = 10;
const FULL: usize = 3;

/// At most this many places in the warning of `callers`.
const CHECK: usize = 8;

/// The build configuration to follow when none is asked for.
pub fn choice() -> String { std::env::var("SCMT_BUILD").ok().filter(|x| !x.is_empty()).unwrap_or_else(|| "Debug".into()) }

/// So many functions that use a macro are named, then only counted.
const THROUGH: usize = 40;
/// What the macros that call a function lead to: their users (caller -> lines), the macros, and for each the places that may use it.
#[derive(Default)]
struct Through { users: BTreeMap<(usize, Option<usize>), Vec<usize>>, macros: Vec<usize>, check: Vec<(usize, Places)> }
type Places = Vec<(usize, usize, Option<usize>)>;

impl Project {
    pub fn load(root: &Path, all: bool, choice: &str) -> Self { Self::again(None, root, all, choice) }
    /// Read the project again after a change; `old` is the same project before it.
    pub fn again(old: Option<Project>, root: &Path, all: bool, choice: &str) -> Self { let (src, g, build, noise) = crate::load(root, all, choice, old.map(|p| (p.src, p.noise))); let parts = src.iter().enumerate().filter(|x| x.1.lang == Lang::Doc).flat_map(|(i, s)| sections(i, &s.text)).collect(); Project { src, g, parts, root: root.into(), build, noise } }
    fn at(&self, f: &Func) -> String { format!("{}:{}", self.src[f.file].path, f.line) }
    pub fn ask(&self, cmd: &str, arg: &str, limit: Option<usize>) -> String {
        if self.src.iter().all(|s| s.lang == Lang::Doc) && cmd != "search" && (cmd != "outline" || self.src.is_empty()) { return format!("No Rust, Python, C or C++ files here: SCMT cannot answer this. Use another tool.{}", self.skipped()) }
        match cmd { "search" => self.search(arg, limit.unwrap_or(20), limit.unwrap_or(PLACES)), "callers" => self.callers(arg, limit.unwrap_or(40)), "callees" => self.callees(arg, limit.unwrap_or(40)), "show" => self.show(arg, limit.unwrap_or(120)), "outline" => self.outline(arg),
            // the last word of `impact` may be the depth
            "impact" => { let (n, d) = arg.rsplit_once(' ').and_then(|(n, d)| Some((n.trim(), d.parse().ok()?))).unwrap_or((arg, 3)); self.impact(n, d, limit.unwrap_or(25)) }
            "path" => { let (a, b) = arg.trim().split_once(' ').unwrap_or((arg.trim(), "")); self.path(a, b.trim()) } _ => format!("unknown command {cmd}") }
    }

    /// Functions meant by "name", "Type::name", "file.rs::name" or "file.rs::Type::name".
    pub fn find(&self, s: &str) -> Vec<usize> {
        let s = s.trim().trim_end_matches("()"); let (file, rest) = match s.split_once("::") { Some((a, b)) if a.contains('.') && (a.contains('/') || has_ext(a)) => (Some(a), b), _ => (None, s) };
        let want = rest.replace('.', "::"); let name = want.rsplit("::").next().unwrap_or("");
        let ok = |f: &Func| f.name == name && file.is_none_or(|p| { let q = &self.src[f.file].path; q == p || q.ends_with(&format!("/{p}")) });
        let all: Vec<usize> = (0..self.g.funcs.len()).filter(|i| ok(&self.g.funcs[*i])).collect(); if !want.contains("::") { return all }
        let q: Vec<usize> = all.iter().copied().filter(|i| { let f = &self.g.funcs[*i]; let q = f.qual.replace('.', "::"); let path = self.src[f.file].path.rsplit_once('.').map_or("", |x| x.0).replace('/', "::"); let full = format!("{path}::{q}"); q == want || full.ends_with(&format!("::{want}")) || full == want }).collect(); q
    }
    pub fn missing(&self, s: &str) -> String {
        let n = s.rsplit([':', '.']).next().unwrap_or(s).to_lowercase(); let mut v: Vec<(usize, String)> = self.g.funcs.iter().map(|f| (distance(&f.name.to_lowercase(), &n), f)).filter(|(d, f)| *d <= 1 + n.len() / 4 || (n.len() > 3 && f.name.to_lowercase().contains(&n))).map(|(d, f)| (d, format!("{} {}", self.at(f), f.qual))).collect(); v.sort(); v.dedup(); v.truncate(8);
        let ty = self.g.types.iter().find(|t| t.name.eq_ignore_ascii_case(&n)).map(|t| format!("\n`{}` is a type at {}; ask for one of its functions.", t.name, self.at(t))).unwrap_or_default();
        format!("No function `{s}` in this project's code.{ty}{}{}", self.skipped(), if v.is_empty() { "\nTry `search` with a few words about what it does.".into() } else { format!("\nSimilar names:\n{}", v.into_iter().map(|x| format!("  {}", x.1)).collect::<Vec<_>>().join("\n")) })
    }
    /// caller -> lines, with "guess" and "mention" kept apart
    pub fn incoming(&self, i: usize, call: bool, guess: bool) -> BTreeMap<(usize, Option<usize>), Vec<usize>> { let mut m: BTreeMap<_, Vec<usize>> = BTreeMap::new(); for e in &self.g.edges { if e.to == i && !e.off && e.call == call && e.guess == guess { let v = m.entry((e.file, e.from)).or_default(); if !v.contains(&e.line) { v.push(e.line) } } } m }
    /// Callers and mentions that the build settings leave out.
    fn left_out(&self, i: usize) -> BTreeMap<(usize, Option<usize>), Vec<usize>> { let mut m: BTreeMap<_, Vec<usize>> = BTreeMap::new(); for e in &self.g.edges { if e.to == i && e.off { let v = m.entry((e.file, e.from)).or_default(); if !v.contains(&e.line) { v.push(e.line) } } } m }
    pub fn uses(&self, f: usize, l: usize) -> Option<bool> { self.build.as_ref().and_then(|b| b.uses(f, l)) }
    fn lines(&self, m: &BTreeMap<(usize, Option<usize>), Vec<usize>>, limit: usize) -> String {
        let mut o = String::new(); for ((f, from), l) in m.iter().take(limit) { let at = l.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","); o += &format!("  {}:{} {}{}\n", self.src[*f].path, at, from.map_or("(top level of the file)", |x| &self.g.funcs[x].qual), self.remarks(*f, *from, l)); }
        if m.len() > limit { o += &format!("  … {} more, raise limit\n", m.len() - limit); } o
    }
    /// C: is the caller a macro, and does an `#if` decide whether the call exists?
    fn remarks(&self, f: usize, from: Option<usize>, l: &[usize]) -> String {
        if self.src[f].lang != Lang::C { return String::new() } let mut o = String::new(); if from.is_some_and(|x| self.g.funcs[x].sig.starts_with('#')) { o += " (macro)" }
        let c = conditions(&self.src[f].text, l); let mut done = vec![]; for (x, c) in l.iter().zip(&c) { if self.uses(f, *x).is_some() || c.is_empty() || done.contains(&c) { continue } done.push(c); o += &if l.len() > 1 { format!(" [line {x} only if {}]", squeeze(c, 80)) } else { format!(" [only if {}]", squeeze(c, 80)) }; } o
    }
    pub fn skipped(&self) -> String { let s = &self.g.skipped; if s.is_empty() { return String::new() } format!("\nVendor folders not read: {}{}. To ask about one, give it as the project folder.", s.iter().take(4).cloned().collect::<Vec<_>>().join(", "), if s.len() > 4 { format!(" and {} more", s.len() - 4) } else { String::new() }) }
    /// Places in skipped vendor code and in assembly files (the interrupt table) that use a C function by name.
    fn beyond(&self, v: &[usize]) -> Vec<String> { let n = v.iter().find(|i| self.linkable(**i)); self.beyond_all(n.map_or(&[][..], std::slice::from_ref)).into_iter().map(|x| x.1).collect() }
    /// Can code outside this file use the function by its name?
    fn linkable(&self, i: usize) -> bool { let f = &self.g.funcs[i]; self.src[f.file].lang == Lang::C && !f.method && !f.sig.starts_with('#') && !f.sig.split_whitespace().any(|w| w == "static") }
    /// The same for several functions, as (name, line of the answer).
    pub fn beyond_all(&self, v: &[usize]) -> Vec<(String, String)> {
        let names: HashSet<&str> = v.iter().filter(|i| self.linkable(**i)).map(|i| self.g.funcs[*i].name.as_str()).collect(); if names.is_empty() { return vec![] }
        let mut files: Vec<std::path::PathBuf> = self.g.assembly.iter().map(|p| self.root.join(p)).collect(); for d in &self.g.skipped { files.extend(crate::vendor::walk(&self.root.join(d), true).0.into_iter().map(|e| e.into_path()).filter(|p| p.extension().and_then(|x| x.to_str()).is_some_and(|x| crate::c::is_c(x) || matches!(x, "s" | "S")))) }
        let word = |x: char| x.is_alphanumeric() || x == '_'; let mut o = vec![];
        for p in files { let Ok(t) = std::fs::read(&p) else { continue }; let t = String::from_utf8_lossy(&t); if names.len() < 9 && !names.iter().any(|n| t.contains(n)) { continue } let asm = p.extension().is_some_and(|x| x.eq_ignore_ascii_case("s"));
            let mut inside = false; for (i, l) in t.lines().enumerate() { let l = &crate::c::bare(l, &mut inside); let mut had: Vec<&str> = vec![]; let mut c = 0;
                for n in l.split(|x| !word(x)) { let at = c; c += n.len(); c += l[c..].chars().next().map_or(0, |x| x.len_utf8()); if !names.contains(n) || had.contains(&n) { continue } had.push(n); let c = at; let a = l[..c].trim(); let w = a.split_whitespace().last().unwrap_or("");
                    let uses = if asm { matches!(a, ".word" | ".long" | "bl" | "b" | "b.w" | "bl.w" | "call" | "call0" | "call8" | "DCD") } else { !a.starts_with(['*', '/', '#']) && !l[..c].contains("//") && (a.is_empty() && l[c + n.len()..].trim_start().starts_with('(') && l.trim_end().ends_with(';') || matches!(w, "return" | "else") || a.ends_with(['=', '(', ',', '&', '{', ';', '|', '!', ')', '}', '?', ':'])) };
                    if uses { o.push((n.to_string(), format!("  {}:{}: {}\n", p.strip_prefix(&self.root).unwrap_or(&p).to_string_lossy(), i + 1, squeeze(l, 80)))) } } } } o
    }
    /// A C function that is called here but defined elsewhere: a library, or skipped vendor code.
    fn foreign(&self, s: &str) -> BTreeMap<(usize, Option<usize>), Vec<usize>> { let n = s.trim().trim_end_matches("()"); let mut m: BTreeMap<_, Vec<usize>> = BTreeMap::new(); for o in self.g.outside.iter().filter(|o| o.name == n) { let v = m.entry((o.file, o.from)).or_default(); if !v.contains(&o.line) { v.push(o.line) } } m }
    /// Places that may call function `i` but are not in its list: calls on something of unknown type, and uses of the
    /// name in code that was never examined (macro bodies, files that do not parse). (file, line, function around it)
    fn unsure(&self, i: usize) -> Vec<(usize, usize, Option<usize>)> {
        let f = &self.g.funcs[i]; let n = f.name.as_str(); let lang = self.src[f.file].lang;
        let linked: HashSet<(usize, usize)> = self.g.edges.iter().filter(|e| self.g.funcs[e.to].name == n).map(|e| (e.file, e.line)).collect();
        let mut v: Vec<(usize, usize, Option<usize>)> = self.g.open.iter().filter(|o| o.name == n && self.src[o.file].lang == lang && (lang == Lang::C || self.fits(f, self.line(o.file, o.line), None))).map(|o| (o.file, o.line, o.from)).collect();
        for (k, s) in self.src.iter().enumerate().filter(|x| x.1.lang == lang && x.1.text.contains(n)) {
            let mut start = 0;
            for (r, l) in s.text.split_inclusive('\n').enumerate() {
                for (c, _) in l.match_indices(n) {
                    if !self.fits(f, l, Some(c)) || self.uses(k, r + 1) == Some(false) || self.g.seen.contains(&(k, r + 1, n.to_string())) || linked.contains(&(k, r + 1)) { continue }
                    let mut at = s.tree.as_ref().and_then(|t| t.root_node().descendant_for_byte_range(start + c, start + c + n.len())); let mut skip = false;
                    while let Some(x) = at { if x.kind().contains("comment") || x.kind().contains("string") && !x.kind().contains("interpolation") && x.kind() != "string" || x.kind() == "attribute_item" || (x.kind() == "string" && !l[..c].contains('{')) { skip = true; break } if x.kind() == "interpolation" { break } at = x.parent(); }
                    if !skip { v.push((k, r + 1, self.around(k, r + 1))) }
                }
                start += l.len();
            }
        }
        if lang == Lang::C && !f.method { for (k, l, a, b) in &self.g.paste { if n.len() > a.len() + b.len() && n.starts_with(a.as_str()) && n.ends_with(b.as_str()) { v.push((*k, *l, self.around(*k, *l))) } } }
        if lang == Lang::Rust && v.iter().any(|x| x.0 != f.file) && let Some(home) = self.private_to(f) { v.retain(|x| x.0 == f.file || self.src[x.0].path.starts_with(&home) || self.expands(x.0, x.1, n)) }
        v.sort(); v.dedup_by_key(|x| (x.0, x.1)); v
    }
    /// Rust: a function without `pub` can only be called from its own module and the modules below it. Gives the folder of
    /// those below (its own file counts too), or None when the function is not private or the files do not tell.
    fn private_to(&self, f: &Func) -> Option<String> {
        let s = &self.src[f.file]; let mut x = s.tree.as_ref()?.root_node().descendant_for_byte_range(f.bytes.0, f.bytes.1)?;
        while x.kind() != "function_item" { x = x.parent()?; if matches!(x.kind(), "source_file" | "token_tree" | "macro_definition" | "macro_invocation") { return None } }
        if crate::graph::fld(x, "name").is_none_or(|k| s.text.get(k.byte_range()) != Some(f.name.as_str())) || crate::graph::kids(x).iter().any(|k| k.kind() == "visibility_modifier") { return None }
        // functions of a trait are as visible as the trait
        let up = x.parent().filter(|p| p.kind() == "declaration_list").and_then(|p| p.parent()); if up.is_some_and(|p| p.kind() == "trait_item" || crate::graph::fld(p, "trait").is_some()) { return None }
        let (dir, file) = s.path.rsplit_once('/').map_or(("", s.path.as_str()), |(d, n)| (d, n)); let dir = if dir.is_empty() { String::new() } else { format!("{dir}/") }; let stem = file.strip_suffix(".rs")?;
        // the root file of a program or a test has its modules next to it, like mod.rs
        let beside = matches!(stem, "mod" | "lib" | "main") || self.src.iter().any(|o| o.path.strip_prefix(&dir).and_then(|r| r.strip_suffix("/mod.rs").or(r.strip_suffix(".rs"))).is_some_and(|m| m != stem && !m.contains('/') && s.text.contains(&format!("mod {m};"))));
        let home = if beside { dir } else { format!("{dir}{stem}/") };
        // #[path = "…"] and include! put files elsewhere in the module tree
        let moved = |o: &Source| { let t: String = o.text.split_whitespace().collect(); t.contains("path=\"") || t.contains("include!(") };
        if self.src.iter().any(|o| o.lang == Lang::Rust && (o.path == s.path || o.path.starts_with(&home)) && moved(o)) { None } else { Some(home) }
    }
    /// Rust: does the name in line `l` stand in code that a macro writes somewhere else (macro_rules!, quote!)?
    fn expands(&self, f: usize, l: usize, n: &str) -> bool {
        let s = &self.src[f]; let Some(t) = &s.tree else { return true }; let start: usize = s.text.split_inclusive('\n').take(l - 1).map(|x| x.len()).sum();
        self.line(f, l).match_indices(n).any(|(c, _)| { let mut at = t.root_node().descendant_for_byte_range(start + c, start + c + n.len()); while let Some(x) = at {
            if matches!(x.kind(), "macro_definition" | "ERROR") || x.kind() == "macro_invocation" && crate::graph::fld(x, "macro").is_none_or(|m| s.text[m.byte_range()].contains("quote")) { return true } at = x.parent(); } false })
    }
    /// The same for several functions of one name; what counts is only the language and whether it is a method.
    pub fn unsure_all(&self, v: &[usize]) -> Vec<(usize, usize, Option<usize>)> {
        let mut kinds = HashSet::new(); let mut c: Vec<_> = v.iter().filter(|i| { let f = &self.g.funcs[**i]; kinds.insert((self.src[f.file].lang as u8, f.method)) }).flat_map(|i| self.unsure(*i)).collect(); c.sort(); c.dedup_by_key(|x| (x.0, x.1)); c
    }
    fn line(&self, f: usize, l: usize) -> &str { self.src[f].text.lines().nth(l - 1).unwrap_or("") }
    /// Is there a call of `f` by its look in line `l` (at column `c`, or anywhere)? Not a definition, and x.name() only for methods.
    fn fits(&self, f: &Func, l: &str, c: Option<usize>) -> bool {
        let word = |x: Option<char>| x.is_some_and(|x| x.is_alphanumeric() || x == '_'); let rust = self.src[f.file].lang == Lang::Rust;
        l.match_indices(&f.name).filter(|x| c.is_none_or(|c| c == x.0)).any(|(p, _)| {
            let (a, b) = (&l[..p], &l[p + f.name.len()..]); if word(a.chars().last()) || word(b.chars().next()) { return false }
            let t = a.trim_end(); let dot = t.ends_with('.') && !t.ends_with("..");
            if self.src[f.file].lang == Lang::C { return b.trim_start().starts_with('(') && (f.method || !(dot || t.ends_with("->"))) }
            let called = { let b = b.trim_start(); b.starts_with('(') || (rust && b.starts_with("::<")) };
            called && !["fn", "def", "class"].iter().any(|k| t.ends_with(k)) && (!rust || !dot || f.method) && !(f.method && !dot && !(rust && t.ends_with("::")))
        })
    }
    fn around(&self, f: usize, l: usize) -> Option<usize> { (0..self.g.funcs.len()).filter(|i| { let x = &self.g.funcs[*i]; x.file == f && x.start <= l && l <= x.end }).min_by_key(|i| self.g.funcs[*i].end - self.g.funcs[*i].start) }
    fn implementations(&self, i: usize) -> Vec<usize> { (0..self.g.funcs.len()).filter(|k| self.g.funcs[*k].of == Some(i)).collect() }
    /// Follows the macros that call `v`: the functions that use them, and the places that may use them.
    fn through(&self, v: &[usize]) -> Through {
        let mut all = v.to_vec(); for i in v { for k in self.implementations(*i) { if !all.contains(&k) { all.push(k) } } }
        let mut to: HashMap<usize, Vec<&Edge>> = HashMap::new(); for e in &self.g.edges { if e.call && !e.off { to.entry(e.to).or_default().push(e) } }
        let up = |i: usize| to.get(&i).into_iter().flatten(); let direct: HashSet<(usize, Option<usize>)> = all.iter().flat_map(|i| up(*i)).map(|e| (e.file, e.from)).collect();
        let mut t = Through::default(); let mut todo = all.clone(); let mut done: HashSet<usize> = all.iter().copied().collect(); let mut n = 0;
        while n < todo.len() { let i = todo[n]; n += 1; for e in up(i) { match e.from {
            Some(m) if self.macro_(m) => if done.insert(m) { todo.push(m); t.macros.push(m) },
            f => if !all.contains(&i) && !direct.contains(&(e.file, f)) { let l = t.users.entry((e.file, f)).or_default(); if !l.contains(&e.line) { l.push(e.line) } } } } }
        t.check = t.macros.iter().take(50).map(|m| (*m, self.unsure(*m))).filter(|x| !x.1.is_empty()).collect(); t
    }
    /// The functions `v` under the names that tell them apart: file::name, or file::Type::name when the file has several.
    fn exact(&self, v: &[usize]) -> Vec<(String, Vec<usize>)> {
        let mut o: Vec<(String, Vec<usize>)> = vec![];
        for i in v {
            let f = &self.g.funcs[*i]; let alone = v.iter().all(|k| { let k = &self.g.funcs[*k]; k.file != f.file || k.qual == f.qual });
            let key = format!("{}::{}", self.src[f.file].path, if alone { &f.name } else { &f.qual });
            match o.iter_mut().find(|x| x.0 == key) { Some(x) => x.1.push(*i), None => o.push((key, vec![*i])) }
        } o
    }
    /// A name that fits several functions: which ones, with their number of callers and the name to ask for next. No caller lists, they would get mixed up.
    fn choose(&self, s: &str, m: Vec<(String, Vec<usize>)>, limit: usize) -> String {
        let count = |v: &[usize], guess: bool| v.iter().map(|i| self.incoming(*i, true, guess).len()).sum::<usize>();
        let mut m: Vec<(usize, usize, String, Vec<usize>)> = m.into_iter().map(|(k, v)| (count(&v, false), count(&v, true), k, v)).collect(); m.sort_by(|a, b| (b.0 + b.1).cmp(&(a.0 + a.1)).then_with(|| a.2.cmp(&b.2)));
        let mut o = format!("{} different functions are called `{s}`, so no callers are listed yet. Pick the one you mean and call `callers` again with its exact name:\n", m.len());
        for (sure, guess, key, v) in m.iter().take(limit) {
            o += &format!("  {key} — {sure} caller{}", if *sure == 1 { "" } else { "s" }); if *guess > 0 { o += &format!(", {guess} likely") }
            let n: usize = v.iter().flat_map(|i| self.implementations(*i)).map(|k| self.incoming(k, true, false).len()).sum(); if n > 0 { o += &format!(", {n} of its implementations") }
            let n = if self.src[self.g.funcs[v[0]].file].lang == Lang::C { self.through(v).users.len() } else { 0 }; if n > 0 { o += &format!(", {n} through macros") } o += "\n";
        }
        if m.len() > limit { o += &format!("  … {} more, raise limit\n", m.len() - limit) } o
    }
    fn callers(&self, s: &str, limit: usize) -> String {
        let v = self.find(s); let m = self.exact(&v); let filed = s.split_once("::").is_some_and(|(a, _)| a.contains('/') || has_ext(a));
        if m.len() > 1 && !filed { return self.choose(s.trim(), m, limit) }
        if v.is_empty() { let m = self.foreign(s); if m.is_empty() { return self.missing(s) } return format!("`{s}` is not defined in the code that was read (a library, or skipped vendor code). {} caller{} by name:\n{}{}", m.len(), if m.len() == 1 { "" } else { "s" }, self.lines(&m, limit), self.skipped().trim_start()) }
        let mut o = String::new(); if v.len() > 6 { o += &format!("{} functions are called `{s}`; showing those with callers, name one as file::name or Type::name to narrow.\n", v.len()); }
        let mut shown = 0; let check = self.unsure_all(&v); let mut through: Vec<usize> = vec![];
        for i in &v {
            let f = &self.g.funcs[*i]; let (sure, guess, refs) = (self.incoming(*i, true, false), self.incoming(*i, true, true), self.incoming(*i, false, false));
            if v.len() > 6 && sure.is_empty() && guess.is_empty() { continue }
            shown += 1; if shown > 6 { if shown == 7 { o += "… more functions of this name left out\n"; } continue }
            o += &format!("{} {} — {} caller{}\n{}", self.at(f), f.qual, sure.len(), if sure.len() == 1 { "" } else { "s" }, self.lines(&sure, limit));
            if !guess.is_empty() { o += &format!("  likely (type unknown, but the only function of this name):\n{}", self.lines(&guess, limit)); }
            if !refs.is_empty() { o += &format!("  passed on or mentioned, not called:\n{}", self.lines(&refs, 10)); }
            let off = self.left_out(*i); if !off.is_empty() { o += &format!("  not in your build ({}), {} place{}:\n{}", self.build.as_ref().map_or("", |b| &b.how), off.len(), if off.len() == 1 { "" } else { "s" }, self.lines(&off, 10)); }
            // a trait function: calls that name an implementation belong to the answer too
            let mut via: Vec<String> = vec![]; for k in self.implementations(*i) { if v.contains(&k) && v.len() <= 6 { continue } for ((file, from), l) in self.incoming(k, true, false) { let l = l.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","); via.push(format!("  {}:{} {} → {}\n", self.src[file].path, l, from.map_or("(top level of the file)", |x| &self.g.funcs[x].qual), self.g.funcs[k].qual)); } }
            if !via.is_empty() { o += &format!("  {} more call one of its implementations:\n{}", via.len(), via.iter().take(limit).map(|x| x.as_str()).collect::<String>()); if via.len() > limit { o += &format!("  … {} more, raise limit\n", via.len() - limit); } }
            if let Some(t) = f.of && !v.contains(&t) && !through.contains(&t) { through.push(t); }
            if !f.note.is_empty() { o += &format!("  Note: {}.\n", f.note); }
        }
        let t = self.through(&v); if !t.users.is_empty() {
            let names: Vec<&str> = t.macros.iter().take(4).map(|m| self.g.funcs[*m].name.as_str()).collect(); let n = t.users.len(); let mut last = usize::MAX;
            o += &format!("  {n} more through {}{}:", names.join(", "), if t.macros.len() > 4 { format!(" and {} more macros", t.macros.len() - 4) } else { String::new() });
            for ((f, from), l) in t.users.iter().take(limit.min(THROUGH)) { let l = l.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(","); o += &if *f != last { format!("\n  {}: ", self.src[*f].path) } else { ", ".into() }; last = *f; o += &format!("{}:{l}", from.map_or("(top level)", |x| &self.g.funcs[x].qual)); }
            o += "\n"; if n > limit.min(THROUGH) { o += &format!("  … {} more; ask for the callers of the macros\n", n - limit.min(THROUGH)) } }
        if shown == 0 { o += "None of them has a caller in this project.\n"; }
        for t in through { let n = self.incoming(t, true, false).len(); if n > 0 { let t = &self.g.funcs[t]; o += &format!("Note: {n} more caller{} the trait function {} and may land here: callers {}::{}\n", if n == 1 { " uses" } else { "s use" }, t.qual, self.src[t.file].path, t.name); } }
        if !self.src.iter().any(|s| s.lang != Lang::Doc && is_test(&s.path)) { o += "This project has no test folders or test files among the code read.\n"; }
        if o.contains(" only if ") { o += &match &self.build { None => "Note: SCMT found no build settings here (compile_commands.json, CubeIDE makefiles or .cproject), so it read every #if branch.\n".to_string(), Some(b) => format!("Note: [only if …]: the build settings ({}) do not decide this condition.\n", b.how) }; }
        let far = self.beyond(&v); let far = if far.is_empty() { String::new() } else { format!("INCOMPLETE: code that SCMT did not analyse (vendor folders, assembly) uses `{}` in {} place{}:\n{}{}", self.g.funcs[v[0]].name, far.len(), if far.len() == 1 { "" } else { "s" }, far.iter().take(5).cloned().collect::<String>(), if far.len() > 5 { format!("  … {} more\n", far.len() - 5) } else { String::new() }) };
        let far = if t.check.is_empty() { far } else { let n: usize = t.check.iter().map(|x| x.1.len()).sum(); let (f, l, _) = t.check[0].1[0]; far + &format!("INCOMPLETE: {n} more place{} may use the macro{} {}, which call{} it; first {}:{l}\n", if n == 1 { "" } else { "s" }, if t.check.len() == 1 { "" } else { "s" },
            t.check.iter().take(4).map(|x| self.g.funcs[x.0].name.as_str()).collect::<Vec<_>>().join(", ") + if t.check.len() > 4 { ", …" } else { "" }, if t.check.len() == 1 { "s" } else { "" }, self.src[f].path) };
        if check.is_empty() { return far + &o }
        let n = check.len(); let mut w = format!("INCOMPLETE: {n} more place{} may call `{}`. UNVERIFIED: not confirmed as callers, don't list them unless you check the code:\n", if n == 1 { "" } else { "s" }, self.g.funcs[v[0]].name);
        for (f, l, from) in check.iter().take(CHECK) { w += &format!("  {}:{} {}: {}\n", self.src[*f].path, l, from.map_or("(top level of the file)", |x| &self.g.funcs[x].qual), squeeze(self.line(*f, *l), 80)); }
        if n > CHECK { w += &format!("  … {} more; find them with a text search for `{}`\n", n - CHECK, self.g.funcs[v[0]].name); } w + &far + &o
    }
    pub fn callers_json(&self, s: &str, limit: usize) -> Value {
        let v = self.find(s); let mut c = vec![]; let mut seen = HashSet::new(); let named = |from: Option<usize>| from.map_or(("<module>", 0), |x| (self.g.funcs[x].name.as_str(), self.g.funcs[x].line));
        let mut all = v.clone(); for i in &v { for k in self.implementations(*i) { if !all.contains(&k) { all.push(k) } } }
        for i in &all { for (guess, m) in [(false, self.incoming(*i, true, false)), (true, self.incoming(*i, true, true))] { for ((f, from), l) in m { let (name, line) = named(from); if seen.insert((f, name.to_string(), line)) { c.push(json!({"file": self.src[f].path, "name": name, "line": line, "at": l, "guess": guess})) } } } }
        if v.is_empty() { for ((f, from), l) in self.foreign(s) { let (name, line) = named(from); c.push(json!({"file": self.src[f].path, "name": name, "line": line, "at": l, "guess": false})) } }
        let far = self.beyond(&v).len(); let found = !c.is_empty();
        c.truncate(limit); let note = v.iter().map(|i| self.g.funcs[*i].note.as_str()).find(|n| !n.is_empty()); let place = |f: usize, from: Option<usize>, at: &[usize]| { let (name, line) = named(from); json!({"file": self.src[f].path, "name": name, "line": line, "at": at}) };
        let t = self.through(&v); let through: Vec<Value> = t.users.iter().take(limit.min(THROUGH)).map(|((f, from), l)| place(*f, *from, l)).collect();
        let check = self.unsure_all(&v); let off: Vec<Value> = v.iter().flat_map(|i| self.left_out(*i)).map(|((f, from), l)| place(f, from, &l)).collect();
        let mentions: Vec<Value> = v.iter().flat_map(|i| self.incoming(*i, false, false)).map(|((f, from), l)| place(f, from, &l)).collect();
        let mut o = json!({"callers": c, "mentions": mentions, "check": check.iter().map(|(f, l, from)| place(*f, *from, &[*l])).collect::<Vec<_>>(), "warning": if v.is_empty() && found { json!("not defined in the code that was read; callers found by name") } else if v.is_empty() { json!("not found") } else if !check.is_empty() { json!(format!("incomplete: {} more places may call it", check.len() + far)) } else if !t.check.is_empty() { json!(format!("incomplete: {} more places may use the macros that call it", t.check.iter().map(|x| x.1.len()).sum::<usize>())) } else if far > 0 { json!(format!("incomplete: used in {far} places of vendor or assembly code")) } else { json!(null) }, "note": note}); if !through.is_empty() { o["through"] = json!(through) } if self.build.is_some() { o["not_in_build"] = json!(off) } o
    }
    fn callees(&self, s: &str, limit: usize) -> String {
        let v = self.find(s); if v.is_empty() { return self.missing(s) } if v.len() > 6 { return self.several(s, &v) }
        let mut o = String::new();
        for i in v { let f = &self.g.funcs[i]; let mut m: BTreeMap<(bool, usize), Vec<usize>> = BTreeMap::new(); for e in self.g.edges.iter().filter(|e| e.from == Some(i) && e.call && !e.off) { let l = m.entry((e.guess, e.to)).or_default(); if !l.contains(&e.line) { l.push(e.line) } }
            o += &format!("{} {} calls {} function{} of this project\n", self.at(f), f.qual, m.len(), if m.len() == 1 { "" } else { "s" });
            for ((g, t), l) in m.iter().take(limit) { let t = &self.g.funcs[*t]; o += &format!("  {} {}{} (line {})\n", self.at(t), t.qual, if *g { " (likely)" } else { "" }, l.iter().map(|x| x.to_string()).collect::<Vec<_>>().join(",")); }
            let off = self.g.edges.iter().filter(|e| e.from == Some(i) && e.call && e.off).map(|e| format!("{} (line {})", self.g.funcs[e.to].name, e.line)).collect::<std::collections::BTreeSet<_>>(); if !off.is_empty() { o += &format!("  not in your build ({}): {}{}\n", self.build.as_ref().map_or("", |b| &b.how), off.iter().take(10).cloned().collect::<Vec<_>>().join(", "), if off.len() > 10 { format!(" and {} more", off.len() - 10) } else { String::new() }) }
            let open: Vec<_> = self.g.open.iter().filter(|x| x.from == Some(i)).map(|x| format!("{} (line {})", x.name, x.line)).take(10).collect(); if !open.is_empty() { o += &format!("  UNDECIDED: {}\n", open.join(", ")); } }
        o + "Calls into libraries are not listed.\n"
    }
    pub fn several(&self, s: &str, v: &[usize]) -> String { format!("{} functions are called `{s}`. Name one as file::name or Type::name:\n{}", v.len(), v.iter().take(25).map(|i| format!("  {} {}", self.at(&self.g.funcs[*i]), self.g.funcs[*i].qual)).collect::<Vec<_>>().join("\n")) }
    fn show(&self, s: &str, limit: usize) -> String {
        let mut v: Vec<&Func> = self.find(s).into_iter().map(|i| &self.g.funcs[i]).collect(); if v.is_empty() { let n = s.rsplit("::").next().unwrap_or(s); v = self.g.types.iter().filter(|t| t.name == n).collect(); } if v.is_empty() { return self.missing(s) }
        if v.len() > 3 { return format!("{} matches for `{s}`. Name one as file::name or Type::name:\n{}", v.len(), v.iter().take(25).map(|f| format!("  {} {}", self.at(f), f.qual)).collect::<Vec<_>>().join("\n")) }
        let mut o = String::new(); for f in v { let t = &self.src[f.file].text; let n = f.end - f.start + 1; o += &format!("{}:{}-{} {}\n", self.src[f.file].path, f.start, f.end, f.qual); for (i, l) in t.lines().enumerate().skip(f.start - 1).take(n.min(limit)) { o += &format!("{:>5}  {l}\n", i + 1); } if n > limit { o += &format!("… {} more lines, raise limit\n", n - limit); } } o
    }
    fn outline(&self, s: &str) -> String {
        let f: Vec<usize> = (0..self.src.len()).filter(|i| { let p = &self.src[*i].path; p == s || p.ends_with(&format!("/{s}")) }).collect();
        if f.is_empty() { let n = s.rsplit('/').next().unwrap_or(s); let near: Vec<_> = self.src.iter().filter(|x| x.path.contains(n)).map(|x| format!("  {}", x.path)).take(10).collect(); return format!("No Rust, Python, C or document file `{s}`.{}{}", self.skipped(), if near.is_empty() { String::new() } else { format!(" Similar:\n{}", near.join("\n")) }) }
        if f.len() > 1 { return format!("Several files match, name one:\n{}", f.iter().take(20).map(|i| format!("  {}", self.src[*i].path)).collect::<Vec<_>>().join("\n")) }
        let mut v: Vec<(usize, String)> = self.g.funcs.iter().filter(|x| x.file == f[0]).map(|x| (x.line, format!("{}{}", if x.qual.contains("::") || x.qual.contains('.') { format!("[{}] ", x.qual.rsplit_once(['.', ':']).unwrap().0.trim_end_matches(':')) } else { String::new() }, squeeze(&x.sig, 110)))).chain(self.g.types.iter().filter(|x| x.file == f[0]).map(|x| (x.line, squeeze(&x.sig, 110)))).chain(self.parts.iter().filter(|p| p.file == f[0]).map(|p| (p.line, p.title.rsplit(" > ").next().unwrap_or("").to_string()))).collect(); v.sort(); v.dedup();
        format!("{}\n{}", self.src[f[0]].path, v.iter().map(|(l, s)| format!("{l:>5}  {s}")).collect::<Vec<_>>().join("\n"))
    }
    fn search(&self, q: &str, limit: usize, places: usize) -> String {
        let mut e = vec![]; let mut what: Vec<(u8, usize)> = vec![];
        for (k, list) in [(0u8, &self.g.funcs), (1, &self.g.types)] { for (i, f) in list.iter().enumerate() {
            let p = &self.src[f.file].path; let body = &self.src[f.file].text[f.bytes.0..f.bytes.1.min(self.src[f.file].text.len())]; let body: String = body.chars().take(6000).collect(); let doc = f.doc.chars().take(600).collect::<String>();
            e.push(Entry { meaning: vec![format!("{} {} {}", f.qual, doc.lines().take(3).collect::<Vec<_>>().join(" "), p.rsplit('/').next().unwrap_or("").split('.').next().unwrap_or("")), format!("{} {}", f.name, doc.lines().next().unwrap_or(""))], fields: vec![(4.0, f.name.clone()), (2.0, doc), (0.5, f.qual.clone()), (0.5, p.clone()), (0.5, f.sig.clone()), (0.4, body)], weight: if is_test(p) || f.name.starts_with("test_") { 0.6 } else if k == 1 { 0.85 } else { 1.0 }, doc: false }); what.push((k, i)); } }
        for (i, p) in self.parts.iter().enumerate() { let (above, own) = p.title.rsplit_once(" > ").unwrap_or(("", &p.title)); let path = &self.src[p.file].path; let stem = path.rsplit('/').next().unwrap_or("").split('.').next().unwrap_or("");
            let mut meaning = vec![if p.title.is_empty() { stem.into() } else { p.title.clone() }, own.into(), format!("{stem} {} {}", p.title, p.text.chars().take(700).collect::<String>())]; meaning.extend(pieces(&p.text, 300).into_iter().map(|x| format!("{own} {x}")));
            e.push(Entry { meaning, fields: vec![(4.0, own.into()), (1.0, above.into()), (2.0, path.clone()), (1.0, p.text.clone())], weight: 1.0, doc: true }); what.push((2, i)); }
        if e.is_empty() { return "Nothing to search: no code or document files here.".into() }
        let r = rank(Model::built_in(), &e, q); let docs = r.iter().filter(|x| what[x.0].0 == 2).count(); let need = if docs == 0 { 0 } else { (limit / 4).max(1) }; let (mut o, mut code, mut doc, mut files) = (String::new(), 0, 0, HashSet::new());
        for (x, s) in r { if s < 0.15 { break } let (k, i) = what[x];
            if k == 2 { let p = &self.parts[i]; if doc >= if self.g.funcs.is_empty() { limit } else { limit / 2 }.min(places) || !files.insert((p.file, p.title.clone(), if p.title.is_empty() { p.line } else { 0 })) { continue } doc += 1; let n = p.title.matches(" > ").count(); let title = p.title.split(" > ").enumerate().map(|(i, t)| if i < n { squeeze(t, 40) } else { t.into() }).collect::<Vec<_>>().join(" > ");
                o += &format!("{}:{} § {}\n", self.src[p.file].path, p.line, title); if doc <= FULL { o += &format!("    {}\n", squeeze(&best_line(&p.text, q), 160)) } }
            else { if code >= limit - need { if doc >= need { break } continue } code += 1; let f = if k == 0 { &self.g.funcs[i] } else { &self.g.types[i] }; let d = f.doc.lines().next().unwrap_or(""); o += &format!("{} {}\n", self.at(f), if f.qual == f.name { squeeze(&f.sig, 120) } else { format!("[{}] {}", f.qual, squeeze(&f.sig, 100)) }); if !d.is_empty() { o += &format!("    {}\n", squeeze(d, 120)); } }
            if code + doc >= limit { break } }
        if o.is_empty() { o = format!("Nothing found for `{q}`.") } o + self.skipped().trim_start()
    }
    pub fn dump(&self) -> Value {
        let mut m: BTreeMap<(&str, &str), Vec<Value>> = BTreeMap::new();
        for e in self.g.edges.iter().filter(|e| e.call) { if let Some(f) = e.from { let (x, t) = (&self.g.funcs[f], &self.g.funcs[e.to]); m.entry((&self.src[t.file].path, &t.name)).or_default().push(json!([self.src[x.file].path, x.name, x.line, e.guess])); } }
        json!({"edges": m.iter().map(|(k, v)| json!([k.0, k.1, v])).collect::<Vec<_>>(), "open": self.g.open.iter().map(|o| &o.name).collect::<Vec<_>>()})
    }
}
fn best_line(t: &str, q: &str) -> String { let w: Vec<String> = crate::search::words(q).into_iter().filter(|x| x.len() > 3).collect(); t.lines().filter(|l| l.trim().len() > 3).max_by_key(|l| { let l = l.to_lowercase(); (w.iter().filter(|x| l.contains(*x)).count() * 1000).saturating_sub(l.len().min(900) / 100) }).unwrap_or("").trim().to_string() }
/// Sections of a document; `title` is the path of headings, "Windows > Current time". Long sections are cut at blank
/// lines into pieces of about 1500 characters. Text taken out of a PDF has no Markdown headings: there a numbered line
/// standing alone ("7.3 Pin functions") counts as one.
fn sections(file: usize, t: &str) -> Vec<Part> {
    let l: Vec<&str> = t.lines().collect(); let marks = headings(&l, false); let marks = if marks.is_empty() { headings(&l, true) } else { marks };
    let mut v: Vec<Part> = vec![]; let mut path: Vec<(usize, String)> = vec![]; let mut marks = marks.into_iter().peekable(); let (mut text, mut line, mut fresh) = (String::new(), 1, false);
    let mut push = |path: &[(usize, String)], text: &mut String, line: usize, fresh: bool| { if fresh || text.trim().len() > 1 { v.push(Part { file, line, title: path.iter().map(|x| x.1.as_str()).collect::<Vec<_>>().join(" > "), text: std::mem::take(text) }) } text.clear() };
    let mut i = 0; while i < l.len() {
        if let Some((_, level, title, skip)) = marks.next_if(|m| m.0 == i) { push(&path, &mut text, line, fresh); path.retain(|x| x.0 < level); path.push((level, title)); line = i + 1; fresh = true; i += skip; continue }
        text += l[i]; text.push('\n'); if text.len() > 1500 && l[i].trim().is_empty() { push(&path, &mut text, line, fresh); line = i + 2; fresh = false } i += 1 }
    push(&path, &mut text, line, fresh); v
}
/// (line index, level, title, lines it takes)
fn headings(l: &[&str], numbered: bool) -> Vec<(usize, usize, String, usize)> {
    let mut v = vec![]; let mut end = 0; let mut fence: Option<&str> = None; let blank = |i: Option<usize>| i.and_then(|i| l.get(i)).is_none_or(|x| x.trim().is_empty());
    for (i, x) in l.iter().enumerate() {
        if i < end { continue }
        let t = x.trim_start(); if let Some(f) = ["```", "~~~"].into_iter().find(|f| t.starts_with(f)) { if fence.is_none() { fence = Some(f) } else if fence == Some(f) { fence = None } continue } if fence.is_some() { continue }
        if numbered {
            let t = x.trim(); let Some((n, r)) = t.split_once(' ') else { continue }; let r = r.trim(); let n = n.trim_end_matches('.');
            if t.len() < 80 && n.len() < 9 && !n.is_empty() && n.split('.').all(|p| !p.is_empty() && p.len() < 3 && p.bytes().all(|c| c.is_ascii_digit())) && r.starts_with(|c: char| c.is_uppercase()) && r.len() > 3 && !r.contains("  ") && !r.ends_with(['.', ',', ';']) && r.chars().filter(|c| c.is_alphabetic()).count() * 10 > r.chars().count() * 7 && blank(i.checked_sub(1)) && blank(Some(i + 1)) { v.push((i, n.split('.').count(), t.to_string(), 1)) }
            continue
        }
        if let Some((level, title, lines)) = html_heading(&l[i..]) { v.push((i, level, title, lines)); end = i + lines; continue }
        let n = x.bytes().take_while(|c| *c == b'#').count(); let r = x[n..].trim().trim_end_matches('#').trim();
        if (1..=6).contains(&n) && (x[n..].starts_with([' ', '\t']) || (n > 1 && x[n..].starts_with(|c: char| c.is_uppercase()))) && !r.is_empty() { v.push((i, n, plain(r), 1)) }
        // a title underlined with === or ---
        else if let Some(u) = l.get(i + 1).map(|u| u.trim_end()) && u.len() > 2 && !t.is_empty() && x.len() < 100 && !x.starts_with([' ', '|', '-', '>', '*']) && blank(i.checked_sub(1)) && (u.bytes().all(|c| c == b'=') || u.bytes().all(|c| c == b'-')) { v.push((i, if u.starts_with('=') { 1 } else { 2 }, plain(t), 2)) }
    } v
}
/// `<h1>` to `<h6>` at the start of the first line, closed within 10 lines: (level, title, lines it takes). Text behind the
/// closing tag belongs to the section, so that line is then not counted. A heading with only a picture has no title: none.
fn html_heading(l: &[&str]) -> Option<(usize, String, usize)> {
    let t = l[0].trim_start(); let b = t.as_bytes(); if l[0].len() - t.len() > 3 || b.len() < 3 || b[0] != b'<' || !b[1].eq_ignore_ascii_case(&b'h') || !(b'1'..=b'6').contains(&b[2]) || !matches!(b.get(3), None | Some(b' ' | b'\t' | b'>')) { return None }
    let close = format!("</h{}>", b[2] as char); let mut s = String::new();
    for (i, x) in l.iter().take(10).enumerate() {
        if ["```", "~~~"].iter().any(|f| x.trim_start().starts_with(f)) { return None }
        let Some(e) = x.to_ascii_lowercase().find(&close) else { s += x; s.push(' '); continue }; let e = e + close.len(); s += &x[..e];
        let t = plain(&s.replace("<br", " <br")).replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&#39;", "'").replace("&nbsp;", " ").replace("&amp;", "&"); let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
        return (!t.is_empty()).then(|| ((b[2] - b'0') as usize, t, if x[e..].trim().is_empty() { i + 1 } else { i }))
    } None
}
/// A heading without HTML tags.
fn plain(s: &str) -> String { let (mut o, mut tag) = (String::new(), false); for c in s.chars() { match c { '<' if s.contains("</") => tag = true, '>' if tag => tag = false, _ if !tag => o.push(c), _ => {} } } o.trim().into() }
fn has_ext(p: &str) -> bool { p.rsplit_once('.').is_some_and(|x| matches!(x.1, "rs" | "py") || crate::c::is_c(x.1)) }
/// For each line: the `#if` conditions around it, without include guards and `__cplusplus`.
fn conditions(t: &str, lines: &[usize]) -> Vec<String> {
    let mut o = vec![String::new(); lines.len()]; let l: Vec<&str> = t.lines().collect(); let mut s: Vec<(String, bool)> = vec![];
    for (i, x) in l.iter().enumerate() {
        for (k, w) in lines.iter().enumerate() { if *w == i + 1 { o[k] = s.iter().filter(|x| x.1).map(|x| x.0.as_str()).collect::<Vec<_>>().join(" and ") } }
        let Some(d) = x.trim_start().strip_prefix('#').map(|d| d.trim_start()) else { continue }; let d = d.split("//").next().unwrap_or("").split("/*").next().unwrap_or("").trim(); let (w, c) = d.split_once(|c: char| !c.is_alphanumeric()).map_or((d, ""), |(w, _)| (w, d[w.len()..].trim()));
        match w {
            "ifdef" => s.push((format!("{c} is defined"), c != "__cplusplus")), "if" => s.push((c.into(), c != "1" && !c.contains("__cplusplus"))),
            "ifndef" => { let guard = l[i + 1..].iter().map(|x| x.trim()).find(|x| !x.is_empty()).is_some_and(|x| x.strip_prefix('#').is_some_and(|x| x.trim_start().strip_prefix("define").is_some_and(|x| x.trim() == c))); s.push((format!("{c} is not defined"), !guard)) }
            "elif" => if let Some(x) = s.last_mut() { x.0 = c.into() }, "else" => if let Some(x) = s.last_mut() { x.0 = format!("not ({})", x.0) }, "endif" => { s.pop(); } _ => {} }
    } o
}
fn distance(a: &str, b: &str) -> usize { let b: Vec<char> = b.chars().collect(); let mut r: Vec<usize> = (0..=b.len()).collect(); for (i, x) in a.chars().enumerate() { let mut p = r[0]; r[0] = i + 1; for j in 0..b.len() { let c = r[j + 1]; r[j + 1] = (p + (x != b[j]) as usize).min(c + 1).min(r[j] + 1); p = c } } r[b.len()] }
/// Paragraphs, joined up to about `max` characters.
fn pieces(t: &str, max: usize) -> Vec<String> {
    let mut v: Vec<String> = vec![]; let mut c = String::new();
    for l in t.lines() { let e = l.trim(); if (e.is_empty() && c.len() * 2 > max) || c.len() + e.len() > max { if !c.trim().is_empty() { v.push(std::mem::take(&mut c)) } c.clear() } c += e; c.push(' '); }
    if !c.trim().is_empty() { v.push(c) } v
}
