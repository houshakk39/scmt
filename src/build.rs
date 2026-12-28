//! C and C++: what the project's own build settings say. Follows the preprocessor through every compiled file (macros and
//! conditions only, no code) and tells for a line whether the build uses it, and for a macro which definition is in force there.
//! Three answers everywhere: yes, no, unknown. Unknown is never treated as no.
use crate::graph::{Graph, Lang, Source, fld, kids};
use std::collections::{HashMap, HashSet};
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};

/// One compiled file: the file, the folder the compiler runs in, -D and -U options, folders for #include.
struct Unit { file: PathBuf, defs: Vec<(String, Option<String>)>, dirs: Vec<PathBuf> }
struct Def { file: usize, line: usize, params: Option<Vec<String>>, body: String }
#[derive(Clone)] enum Mac { Is(Arc<Def>), Not, Maybe }
enum Dir { If(String), Ifdef(String), Ifndef(String, bool), Elif(String), Else, End, Define(Arc<str>, Arc<Def>), Undef(Arc<str>), Include(String, bool), Other }
struct File { id: usize, dir: PathBuf, lines: usize, dirs: Vec<(usize, Dir)> }
/// Per compiled file: what happened to the macros of interest, and where in each file of the project the count stood.
#[derive(Default)] struct Trace { hist: HashMap<Arc<str>, Vec<(u32, Mac)>>, at: HashMap<usize, Vec<(usize, u32)>> }
/// `state`: per file of the project, per line: 0 never reached, 1 left out, 2 unknown, 3 used.
pub struct Build { pub how: String, state: Vec<Vec<u8>>, traces: Vec<Trace>, by_file: HashMap<usize, Vec<usize>> }
/// The macro in force at a place: this definition (file of the project, line), none, or unknown.
pub enum Force<'a> { This(Option<(usize, usize)>, &'a Option<Vec<String>>, &'a str), None, Unknown }

const STD: [&str; 42] = ["assert.h", "complex.h", "ctype.h", "errno.h", "fenv.h", "float.h", "inttypes.h", "iso646.h", "limits.h", "locale.h", "math.h", "setjmp.h", "signal.h", "stdalign.h", "stdarg.h", "stdatomic.h", "stdbool.h", "stddef.h", "stdint.h", "stdio.h", "stdlib.h", "stdnoreturn.h", "string.h", "strings.h", "tgmath.h", "threads.h", "time.h", "uchar.h", "wchar.h", "wctype.h", "unistd.h", "malloc.h", "reent.h", "arm_acle.h", "arm_neon.h", "arm_mve.h", "arm_cmse.h", "fcntl.h", "sys/stat.h", "sys/types.h", "sys/time.h", "sys/times.h"];
/// Set by other compilers than gcc.
const FOREIGN: [&str; 9] = ["__ICCARM__", "__CC_ARM", "__ARMCC_VERSION", "__TASKING__", "__TI_ARM__", "__CSMC__", "_MSC_VER", "__clang__", "__GHS__"];
const GCC: [&str; 8] = ["__GNUC__", "__GNUC_MINOR__", "__STDC__", "__STDC_VERSION__", "__FILE__", "__LINE__", "__CHAR_BIT__", "__BYTE_ORDER__"];

/// `../a/./b` without the dots.
fn tidy(p: &Path) -> PathBuf { let mut o = PathBuf::new(); for c in p.components() { match c { Component::ParentDir => { o.pop(); } Component::CurDir => {} c => o.push(c) } } o }
/// A command line split like a shell does.
fn words(s: &str) -> Vec<String> {
    let (mut v, mut w, mut q, mut any) = (vec![], String::new(), None, false); let mut c = s.chars();
    while let Some(x) = c.next() { match (q, x) {
        (Some(a), b) if a == b => q = None, (None, '"' | '\'') => { q = Some(x); any = true }
        (None | Some('"'), '\\') => { if let Some(n) = c.next() { w.push(n) } any = true }
        (None, x) if x.is_whitespace() => { if any { v.push(std::mem::take(&mut w)) } any = false } (_, x) => { w.push(x); any = true } } }
    if any { v.push(w) } v
}
fn unit(file: PathBuf, dir: &Path, args: &[String], fix: &dyn Fn(PathBuf) -> PathBuf) -> Unit {
    let mut u = Unit { file, defs: vec![], dirs: vec![] }; let mut i = 0;
    while i < args.len() { let a = args[i].as_str(); i += 1;
        let Some((k, r)) = ["-isystem", "-iquote", "-idirafter", "-I", "-D", "-U"].iter().find_map(|k| a.strip_prefix(k).map(|r| (*k, r))) else { continue };
        let v = if r.is_empty() { i += 1; args.get(i - 1).cloned().unwrap_or_default() } else { r.to_string() };
        match k { "-D" => { let (n, b) = v.split_once('=').unwrap_or((&v, "1")); u.defs.push((n.into(), Some(b.into()))) } "-U" => u.defs.push((v, None)), _ => u.dirs.push(fix(tidy(&dir.join(v)))) } }
    u
}
/// Build files below `root`, at most six folders deep.
fn find(d: &Path, deep: usize, out: &mut Vec<PathBuf>) {
    let Ok(r) = std::fs::read_dir(d) else { return }; let mut v: Vec<_> = r.flatten().collect(); v.sort_by_key(|e| e.file_name());
    for e in v { let n = e.file_name(); let n = n.to_string_lossy(); let Ok(t) = e.file_type() else { continue };
        if t.is_dir() { if deep > 0 && !matches!(&*n, ".git" | "node_modules" | "target" | ".settings" | "managed_components") { find(&e.path(), deep - 1, out) } }
        else if matches!(&*n, "compile_commands.json" | "subdir.mk" | ".cproject") { out.push(e.path()) } }
}
fn units(root: &Path, choice: &str, src: &[Source]) -> Option<(String, Vec<Unit>)> {
    let mut f = vec![]; find(root, 6, &mut f); let is = |p: &PathBuf, n: &str| p.file_name().is_some_and(|x| x == n); let rel = |p: &Path| p.strip_prefix(root).unwrap_or(p).to_string_lossy().to_string();
    let pick = |v: Vec<PathBuf>, up: &dyn Fn(&Path) -> String| { let want = |c: &str| v.iter().filter(|p| up(p).eq_ignore_ascii_case(c)).cloned().collect::<Vec<_>>(); let a = want(choice); if !a.is_empty() { return a } let Some(first) = v.first().map(|p| up(p)) else { return vec![] }; want(&first) };
    // the paths of another computer: the longest end that exists here
    let fix = |p: PathBuf| { if !p.is_absolute() || p.exists() { return p } let c: Vec<_> = p.components().skip(1).collect(); (1..c.len()).map(|i| root.join(c[i..].iter().collect::<PathBuf>())).find(|q| q.exists()).unwrap_or(p) };
    // compile_commands.json: the one in the chosen build folder, else the newest
    let mut db: Vec<PathBuf> = f.iter().filter(|p| is(p, "compile_commands.json")).cloned().collect(); db.sort_by_key(|p| std::cmp::Reverse(p.metadata().and_then(|m| m.modified()).ok()));
    let db = db.iter().find(|p| p.parent().and_then(|d| d.file_name()).is_some_and(|n| n.eq_ignore_ascii_case(choice))).or(db.first());
    if let Some(p) = db && let Ok(t) = std::fs::read(p) && let Ok(serde_json::Value::Array(v)) = serde_json::from_slice(&t) {
        let u: Vec<Unit> = v.iter().filter_map(|e| { let d = PathBuf::from(e["directory"].as_str()?); let a = e["command"].as_str().map(words).or_else(|| Some(e["arguments"].as_array()?.iter().filter_map(|x| x.as_str().map(String::from)).collect()))?;
            // options kept in a file: @flags
            let a: Vec<String> = a.into_iter().flat_map(|x| x.strip_prefix('@').and_then(|f| std::fs::read_to_string(d.join(f)).ok()).map_or_else(|| vec![x.clone()], |t| words(&t))).collect();
            let f = fix(tidy(&d.join(e["file"].as_str()?))); Some(unit(f, &d, &a, &fix)) }).collect();
        if !u.is_empty() { return Some((rel(p), u)) } }
    // CubeIDE's makefiles: Debug/Core/Src/subdir.mk
    let top = |p: &Path| { let mut d = p.parent(); while let Some(x) = d { if x.join("makefile").exists() || x.join("sources.mk").exists() { return Some(x.to_path_buf()) } if x == root { break } d = x.parent() } None };
    let name = |p: &Path| top(p).and_then(|d| Some(d.file_name()?.to_string_lossy().to_string())).unwrap_or_default();
    let mk: Vec<PathBuf> = f.iter().filter(|p| is(p, "subdir.mk") && top(p).is_some()).cloned().collect(); let mut u = vec![]; let mut how = vec![];
    for p in pick(mk, &name) { let (Some(b), Ok(t)) = (top(&p), std::fs::read_to_string(&p)) else { continue };
        for (list, ext) in [("C_SRCS", "c"), ("CPP_SRCS", "cpp"), ("CC_SRCS", "cc"), ("CXX_SRCS", "cxx")] {
            let Some(cmd) = t.lines().skip_while(|l| !(l.contains(&format!("%.{ext} ")) && l.contains(".o"))).skip(1).find(|l| l.contains("-gcc ") || l.contains("-g++ ")) else { continue };
            // what make fills in, $(@:%.o=%.d), holds no options
            let a = words(cmd); let Some(s) = t.split(&format!("\n{list} +=")).nth(1).or_else(|| t.strip_prefix(&format!("{list} +="))) else { continue };
            for l in s.lines().skip(1).map(|l| l.trim().trim_end_matches('\\').trim()).take_while(|l| !l.is_empty()) { u.push(unit(fix(tidy(&b.join(l.trim_matches('"')))), &b, &a, &fix)) } }
        if !how.contains(&b) { how.push(b) } }
    if !u.is_empty() { return Some((how.iter().map(|d| format!("{}/", rel(d))).take(3).collect::<Vec<_>>().join(", ") + " (makefiles)", u)) }
    // CubeIDE's project file
    let mut how = vec![];
    for p in f.iter().filter(|p| is(p, ".cproject")) { let Ok(t) = std::fs::read_to_string(p) else { continue }; let dir = p.parent()?;
        let part: Vec<&str> = t.split("<cconfiguration ").skip(1).collect(); let named = |x: &str| x.split("<storageModule").nth(1).and_then(|s| s.split("name=\"").nth(1)).and_then(|s| s.split('"').next()).unwrap_or("").to_string();
        let Some(c) = part.iter().find(|x| named(x).eq_ignore_ascii_case(choice)).or(part.first()) else { continue }; let n = named(c); let out = dir.join(if n.is_empty() { "Debug" } else { &n }); let mut a = vec![];
        for o in c.split("<option ").skip(1) { let o = o.split("</option>").next().unwrap_or(""); let head = o.split('>').next().unwrap_or(""); if head.contains(".assembler.") { continue }
            let k = if head.contains("definedsymbols") || head.contains("valueType=\"definedSymbols\"") { "-D" } else if head.contains("includepaths") || head.contains("valueType=\"includePath\"") { "-I" } else { continue }; if head.ends_with('/') { continue }
            for v in o.split("<listOptionValue ").skip(1).filter_map(|x| x.split("value=\"").nth(1)?.split('"').next()) { let v = v.replace("&quot;", "").replace("&amp;", "&"); if v.is_empty() { continue }
                let v = if let Some(x) = v.strip_prefix("${workspace_loc:/") { dir.join(x.trim_end_matches('}').split_once('/').map_or("", |x| x.1)).to_string_lossy().into() } else { v }; if !a.contains(&format!("{k}{v}")) { a.push(format!("{k}{v}")) } } }
        if !a.iter().any(|x| x.starts_with("-D")) { continue }
        let at = rel(dir); let before = u.len(); for s in src.iter().filter(|s| s.lang == Lang::C && (at.is_empty() || s.path.starts_with(&format!("{at}/"))) && ["c", "cpp", "cc", "cxx"].iter().any(|e| s.path.ends_with(&format!(".{e}")))) { u.push(unit(root.join(&s.path), &out, &a, &fix)) }
        if u.len() > before { how.push(format!("{} ({n})", rel(p))) } }
    (!u.is_empty()).then(|| (how.into_iter().take(3).collect::<Vec<_>>().join(", "), u))
}

/// The directives of a file, comments removed, continued lines joined.
fn directives(t: &str, id: usize) -> (usize, Vec<(usize, Dir)>) {
    let l: Vec<&str> = t.lines().collect(); let (mut v, mut i, mut inside): (Vec<(usize, Dir)>, _, _) = (vec![], 0, false);
    while i < l.len() { let at = i; let was = inside; let first = strip(l[i], &mut inside); i += 1; let Some(d) = first.trim_start().strip_prefix('#').filter(|_| !was) else { continue };
        let mut d = d.trim().to_string(); let mut raw = l[at]; while raw.trim_end().ends_with('\\') && i < l.len() { d = format!("{} {}", d.trim_end().trim_end_matches('\\'), strip(l[i], &mut inside).trim()); raw = l[i]; i += 1 }
        let (w, r) = d.split_at(d.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(d.len())); let r = r.trim(); let name = |s: &str| s.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect::<String>();
        let x = match w { "if" => Dir::If(r.into()), "ifdef" => Dir::Ifdef(name(r)), "ifndef" => Dir::Ifndef(name(r), false), "elif" => Dir::Elif(r.into()), "else" => Dir::Else, "endif" => Dir::End, "undef" => Dir::Undef(name(r).into()),
            "define" => { let n = name(r); let b = &r[n.len()..]; let (params, body) = match b.strip_prefix('(').and_then(|x| x.split_once(')')) { Some((p, b)) => (Some(p.split(',').map(|x| x.trim().to_string()).filter(|x| !x.is_empty()).collect()), b), None => (None, b) };
                // `#ifndef X` right before `#define X`: a guard
                if let Some((_, Dir::Ifndef(m, g))) = v.last_mut() && *m == n { *g = true }
                Dir::Define(n.into(), Arc::new(Def { file: id, line: at + 1, params, body: body.trim().into() })) }
            "include" | "include_next" => match r.chars().next() { Some('"') => Dir::Include(r[1..].split('"').next().unwrap_or("").into(), true), Some('<') => Dir::Include(r[1..].split('>').next().unwrap_or("").into(), false), _ => Dir::Include(r.into(), false) }, _ => Dir::Other };
        v.push((i, x)) }
    (l.len(), v)
}
/// Like c::bare, but strings stay.
fn strip(l: &str, inside: &mut bool) -> String {
    let b = l.as_bytes(); let (mut o, mut i) = (vec![], 0);
    while i < b.len() { if *inside { if b[i] == b'*' && b.get(i + 1) == Some(&b'/') { *inside = false; i += 1 } i += 1; continue }
        match b[i] { b'/' if b.get(i + 1) == Some(&b'/') => break, b'/' if b.get(i + 1) == Some(&b'*') => { *inside = true; o.push(b' '); i += 2; continue }
            q @ (b'"' | b'\'') => { o.push(q); i += 1; while i < b.len() && b[i] != q { if b[i] == b'\\' && i + 1 < b.len() { o.push(b[i]); i += 1 } o.push(b[i]); i += 1 } if i < b.len() { o.push(q) } } c => o.push(c) } i += 1 }
    String::from_utf8_lossy(&o).into_owned()
}

/// Files already read, shared by all threads. A file outside the project gets a number above those of the project.
struct Files { known: HashMap<PathBuf, usize>, read: Mutex<HashMap<PathBuf, Option<Arc<File>>>>, next: std::sync::atomic::AtomicUsize }
impl Files {
    fn get(&self, p: &Path) -> Option<Arc<File>> {
        if let Some(f) = self.read.lock().unwrap().get(p) { return f.clone() }
        let f = std::fs::read(p).ok().map(|t| { let id = p.canonicalize().ok().and_then(|c| self.known.get(&c).copied()).unwrap_or_else(|| self.next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)); let (lines, dirs) = directives(&String::from_utf8_lossy(&t), id); Arc::new(File { id, dir: p.parent().unwrap_or(p).into(), lines, dirs }) });
        self.read.lock().unwrap().entry(p.into()).or_insert(f).clone()
    }
}
struct Run<'a> { files: &'a Files, u: &'a Unit, want: &'a HashSet<String>, own: usize, tab: HashMap<Arc<str>, Mac>, blind: bool, cpp: bool, seq: u32, trace: Trace, state: HashMap<usize, Vec<u8>>, once: HashSet<usize>, budget: usize }
fn not(a: Option<bool>) -> Option<bool> { a.map(|x| !x) }
fn and(a: Option<bool>, b: Option<bool>) -> Option<bool> { match (a, b) { (Some(false), _) | (_, Some(false)) => Some(false), (Some(true), Some(true)) => Some(true), _ => None } }
fn or(a: Option<bool>, b: Option<bool>) -> Option<bool> { not(and(not(a), not(b))) }
impl Run<'_> {
    fn defined(&self, n: &str, guard: bool) -> Option<bool> {
        match self.tab.get(n) { Some(Mac::Is(_)) => return Some(true), Some(Mac::Not) => return Some(false), Some(Mac::Maybe) => return None, None => {} }
        if n == "__cplusplus" { return Some(self.cpp) } if FOREIGN.contains(&n) { return Some(false) } if GCC.contains(&n) { return Some(true) } if guard { return Some(false) }
        let library = n.ends_with("_MAX") || n.ends_with("_MIN") || n.starts_with("M_") || matches!(n, "NULL" | "EOF" | "errno" | "BUFSIZ" | "assert" | "INFINITY" | "NAN" | "offsetof" | "bool" | "true" | "false");
        // compilers define many names that start with __; ST's own do not come from there
        if self.blind || library || (n.starts_with("__") && !n.starts_with("__HAL") && !n.starts_with("__STM32")) { None } else { Some(false) }
    }
    fn set(&mut self, n: &Arc<str>, m: Mac) { if self.want.contains(&**n) { self.seq += 1; self.trace.hist.entry(n.clone()).or_default().push((self.seq, m.clone())) } self.tab.insert(n.clone(), m); }
    fn value(&self, n: &str, deep: usize) -> Option<i64> { match self.tab.get(n) { Some(Mac::Is(d)) if d.params.is_none() && deep < 20 => self.eval(&d.body, deep + 1), Some(Mac::Is(_) | Mac::Maybe) => None, _ => match self.defined(n, false) { Some(false) => Some(0), _ => None } } }
    fn eval(&self, s: &str, deep: usize) -> Option<i64> { let t = lex(s)?; let mut e = Expr { t: &t, i: 0, r: self, deep }; let v = e.tern()?; if e.i == t.len() { v } else { None } }
    fn include(&self, f: &File, n: &str, quoted: bool) -> Option<PathBuf> { let a = quoted.then_some(&f.dir); a.into_iter().chain(&self.u.dirs).map(|d| tidy(&d.join(n))).find(|p| self.files.get(p).is_some()) }
    fn mark(&mut self, f: &File, from: usize, to: usize, s: Option<bool>) { if f.id >= self.own || from > to { return } let v = self.state.entry(f.id).or_insert_with(|| vec![0; f.lines + 2]); let k = match s { Some(false) => 1, None => 2, Some(true) => 3 }; for x in &mut v[from..=to] { *x = (*x).max(k) } }
    fn file(&mut self, f: &Arc<File>, outer: Option<bool>, deep: usize) {
        if self.budget == 0 { self.blind = true; return } self.budget -= 1;
        // (state around the condition, an earlier branch was taken, state now)
        let mut st: Vec<(Option<bool>, Option<bool>, Option<bool>)> = vec![]; let mut now = outer; let mut at = 1; let seqs = f.id < self.own && !self.trace.at.contains_key(&f.id); let mut marks = vec![(1, self.seq)];
        for (l, d) in &f.dirs { self.mark(f, at, *l, now); at = l + 1;
            match d {
                Dir::If(_) | Dir::Ifdef(_) | Dir::Ifndef(..) => { let c = if now == Some(false) { Some(false) } else { match d { Dir::If(e) => self.eval(e, 0).map(|x| x != 0), Dir::Ifdef(n) => self.defined(n, false), Dir::Ifndef(n, g) => not(self.defined(n, *g)), _ => None } }; st.push((now, c, and(now, c))); now = and(now, c) }
                Dir::Elif(e) => if let Some((up, taken, _)) = st.pop() { let c = if up == Some(false) || taken == Some(true) { Some(false) } else { self.eval(e, 0).map(|x| x != 0) }; now = and(and(up, not(taken)), c); st.push((up, or(taken, c), now)) },
                Dir::Else => if let Some((up, taken, _)) = st.pop() { now = and(up, not(taken)); st.push((up, Some(true), now)) },
                Dir::End => if let Some((up, ..)) = st.pop() { now = up },
                Dir::Define(n, d) => match now { Some(true) => self.set(n, Mac::Is(d.clone())), None => self.set(n, Mac::Maybe), _ => {} },
                Dir::Undef(n) => match now { Some(true) => self.set(n, Mac::Not), None => self.set(n, Mac::Maybe), _ => {} },
                Dir::Include(n, q) if now != Some(false) => {
                    let name = if n.starts_with(|c: char| c.is_alphabetic() || c == '_') && !q && !n.contains('.') { match self.tab.get(n.as_str()) { Some(Mac::Is(d)) => d.body.trim_matches(['"', '<', '>']).to_string(), _ => n.clone() } } else { n.clone() };
                    match self.include(f, &name, *q) { Some(p) => { let g = self.files.get(&p).unwrap(); if deep < 80 && (now.is_some() || self.once.insert(g.id)) { self.file(&g, now, deep + 1) } } None => if now == Some(true) && !STD.contains(&name.as_str()) && (*q || name.ends_with(".h") || !self.cpp) { self.blind = true } } }
                _ => {} }
            marks.push((at, self.seq)) }
        self.mark(f, at, f.lines.max(at), now); if seqs { self.trace.at.insert(f.id, marks); }
    }
}
#[derive(PartialEq, Clone)] enum Tok { Num(i64), Id(String), Op(&'static str) }
const OPS: [&str; 23] = ["<<", ">>", "<=", ">=", "==", "!=", "&&", "||", "<", ">", "+", "-", "*", "/", "%", "&", "|", "^", "!", "~", "?", ":", ","];
fn lex(s: &str) -> Option<Vec<Tok>> {
    let mut v = vec![]; let mut s = s.trim_start(); 
    while let Some(c) = s.chars().next() { let n;
        if c.is_ascii_digit() { n = s.find(|c: char| !c.is_ascii_alphanumeric()).unwrap_or(s.len()); let t = s[..n].trim_end_matches(['u', 'U', 'l', 'L']); v.push(Tok::Num(if let Some(h) = t.strip_prefix("0x").or(t.strip_prefix("0X")) { u64::from_str_radix(h, 16).ok()? as i64 } else if let Some(b) = t.strip_prefix("0b") { i64::from_str_radix(b, 2).ok()? } else if t.len() > 1 && t.starts_with('0') { i64::from_str_radix(t, 8).ok()? } else { t.parse().ok()? })) }
        else if c.is_alphabetic() || c == '_' { n = s.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(s.len()); v.push(Tok::Id(s[..n].into())) }
        else if c == '(' || c == ')' { n = 1; v.push(Tok::Op(if c == '(' { "(" } else { ")" })) }
        else { let o = OPS.iter().find(|o| s.starts_with(**o))?; n = o.len(); v.push(Tok::Op(o)) }
        s = s[n..].trim_start() } Some(v)
}
/// The outer Option: does it parse? The inner one: is the value known?
struct Expr<'a, 'b> { t: &'a [Tok], i: usize, r: &'a Run<'b>, deep: usize }
impl Expr<'_, '_> {
    fn eat(&mut self, o: &str) -> bool { let y = matches!(self.t.get(self.i), Some(Tok::Op(x)) if *x == o); self.i += y as usize; y }
    fn tern(&mut self) -> Option<Option<i64>> { let c = self.bin(0)?; if !self.eat("?") { return Some(c) } let a = self.tern()?; if !self.eat(":") { return None } let b = self.tern()?; Some(match c { Some(0) => b, Some(_) => a, None => None }) }
    fn bin(&mut self, level: usize) -> Option<Option<i64>> {
        const L: [&[&str]; 10] = [&["||"], &["&&"], &["|"], &["^"], &["&"], &["==", "!="], &["<", ">", "<=", ">="], &["<<", ">>"], &["+", "-"], &["*", "/", "%"]];
        if level == L.len() { return self.one() } let mut a = self.bin(level + 1)?;
        while let Some(o) = L[level].iter().find(|o| matches!(self.t.get(self.i), Some(Tok::Op(x)) if x == *o)) { self.i += 1; let b = self.bin(level + 1)?; let t = |x: Option<i64>| x.map(|x| x != 0);
            a = match *o { "||" => or(t(a), t(b)).map(|x| x as i64), "&&" => and(t(a), t(b)).map(|x| x as i64), o => match (a, b) { (Some(a), Some(b)) => match o { "|" => Some(a | b), "^" => Some(a ^ b), "&" => Some(a & b), "==" => Some((a == b) as i64), "!=" => Some((a != b) as i64), "<" => Some((a < b) as i64), ">" => Some((a > b) as i64), "<=" => Some((a <= b) as i64), ">=" => Some((a >= b) as i64), "<<" => Some(a.wrapping_shl(b as u32)), ">>" => Some(a.wrapping_shr(b as u32)), "+" => Some(a.wrapping_add(b)), "-" => Some(a.wrapping_sub(b)), "*" => Some(a.wrapping_mul(b)), "/" => a.checked_div(b), _ => a.checked_rem(b) }, _ => None } } }
        Some(a)
    }
    fn one(&mut self) -> Option<Option<i64>> {
        if self.eat("!") { return Some(self.one()?.map(|x| (x == 0) as i64)) } if self.eat("-") { return Some(self.one()?.map(|x| x.wrapping_neg())) } if self.eat("+") { return self.one() } if self.eat("~") { return Some(self.one()?.map(|x| !x)) }
        if self.eat("(") { let v = self.tern()?; return self.eat(")").then_some(v) }
        let t = self.t.get(self.i)?.clone(); self.i += 1;
        match t { Tok::Num(n) => Some(Some(n)), Tok::Id(n) if n == "defined" => { let p = self.eat("("); let Some(Tok::Id(n)) = self.t.get(self.i) else { return None }; self.i += 1; if p && !self.eat(")") { return None } Some(self.r.defined(n, false).map(|x| x as i64)) }
            Tok::Id(n) => { if self.eat("(") { let mut d = 1; while d > 0 { match self.t.get(self.i)? { Tok::Op("(") => d += 1, Tok::Op(")") => d -= 1, _ => {} } self.i += 1 } return Some(None) } Some(self.r.value(&n, self.deep)) } _ => None }
    }
}

impl Build {
    /// `want`: the names whose definitions matter later.
    pub fn new(root: &Path, src: &[Source], choice: &str, want: &HashSet<String>) -> Option<Build> {
        if choice == "none" || !src.iter().any(|s| s.lang == Lang::C) { return None } let (how, units) = units(root, choice, src)?;
        let known: HashMap<PathBuf, usize> = src.iter().enumerate().filter(|x| x.1.lang == Lang::C).filter_map(|(i, s)| Some((root.join(&s.path).canonicalize().ok()?, i))).collect();
        let mut seen = HashSet::new(); let units: Vec<Unit> = units.into_iter().filter(|u| u.file.canonicalize().is_ok_and(|c| known.contains_key(&c) && seen.insert(c))).collect(); if units.is_empty() { return None }
        let files = Files { known, read: Mutex::new(HashMap::new()), next: src.len().into() }; let next = std::sync::atomic::AtomicUsize::new(0); let n = std::thread::available_parallelism().map_or(4, |x| x.get());
        let done = Mutex::new((vec![vec![]; src.len()], vec![]));
        std::thread::scope(|s| for _ in 0..n { s.spawn(|| while let Some(u) = units.get(next.fetch_add(1, std::sync::atomic::Ordering::Relaxed)) {
            let Some(f) = files.get(&u.file) else { continue }; let cpp = u.file.extension().is_some_and(|x| x != "c");
            let mut r = Run { files: &files, u, want, own: src.len(), tab: HashMap::new(), blind: false, cpp, seq: 0, trace: Trace::default(), state: HashMap::new(), once: HashSet::new(), budget: 20_000 };
            for (n, b) in &u.defs { let (n, p) = n.split_once('(').map_or((n.as_str(), None), |(n, p)| (n, Some(p.trim_end_matches(')').split(',').map(|x| x.trim().to_string()).collect()))); r.set(&n.into(), b.as_ref().map_or(Mac::Not, |b| Mac::Is(Arc::new(Def { file: usize::MAX, line: 0, params: p, body: b.clone() })))) }
            r.file(&f, Some(true), 0); let mut d = done.lock().unwrap();
            for (i, v) in r.state { let o: &mut Vec<u8> = &mut d.0[i]; if o.is_empty() { *o = v } else { for (a, b) in o.iter_mut().zip(v) { *a = (*a).max(b) } } } d.1.push(r.trace);
        }); });
        let (state, traces) = done.into_inner().unwrap(); let mut by_file: HashMap<usize, Vec<usize>> = HashMap::new(); for (i, t) in traces.iter().enumerate() { for f in t.at.keys() { by_file.entry(*f).or_default().push(i) } }
        Some(Build { how, state, traces, by_file })
    }
    /// Does the build use this line?
    pub fn uses(&self, f: usize, line: usize) -> Option<bool> { match self.state.get(f).and_then(|v| v.get(line)) { Some(3) => Some(true), Some(1) => Some(false), _ => None } }
    /// Which definition of macro `n` is in force at this line? Known only if every file that is compiled with it agrees.
    pub fn force(&self, f: usize, line: usize, n: &str) -> Force<'_> {
        let mut r: Option<Option<&Def>> = None;
        for t in self.by_file.get(&f).into_iter().flatten().map(|i| &self.traces[*i]) {
            let a = &t.at[&f]; let q = a[a.partition_point(|x| x.0 <= line).max(1) - 1].1; let h = t.hist.get(n).map_or(&[][..], |h| h); let i = h.partition_point(|x| x.0 <= q);
            let d = match i.checked_sub(1).map(|i| &h[i].1) { Some(Mac::Is(d)) => Some(&**d), Some(Mac::Maybe) => return Force::Unknown, _ => None };
            match r { None => r = Some(d), Some(o) => if o.map(|d| (d.file, d.line)) != d.map(|d| (d.file, d.line)) { return Force::Unknown } } }
        match r { None => Force::Unknown, Some(None) => Force::None, Some(Some(d)) => Force::This((d.file < self.state.len()).then_some((d.file, d.line)), &d.params, &d.body) }
    }
}
/// Is the parameter used in the body, other than as text (#x)?
fn used(b: &str, p: &str) -> bool { let w = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_'); b.match_indices(p).any(|(i, _)| { let a = b[..i].trim_end(); !w(b[..i].chars().last()) && !w(b[i + p.len()..].chars().next()) && (!a.ends_with('#') || a.ends_with("##")) }) }
/// Functions whose name is also defined as a macro.
fn same(g: &Graph, src: &[Source]) -> Vec<String> {
    let f: HashSet<&str> = g.funcs.iter().filter(|f| src[f.file].lang == Lang::C && !f.sig.starts_with('#')).map(|f| f.name.as_str()).collect();
    src.iter().filter(|s| s.lang == Lang::C).flat_map(|s| s.text.lines()).filter_map(|l| { let l = l.trim_start().strip_prefix('#')?.trim_start().strip_prefix("define")?.trim_start(); let n = &l[..l.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(l.len())]; f.contains(n).then(|| n.to_string()) }).collect()
}
/// Marks the calls that the build leaves out: `Edge::off`.
pub fn apply(g: &mut Graph, src: &[Source], root: &Path, choice: &str) -> Option<Build> {
    let want: HashSet<String> = g.funcs.iter().filter(|f| src[f.file].lang == Lang::C && f.sig.starts_with('#')).map(|f| f.name.clone()).chain(same(g, src)).collect(); let b = Build::new(root, src, choice, &want)?;
    let starts: HashMap<usize, Vec<usize>> = g.edges.iter().map(|e| e.file).collect::<HashSet<_>>().into_iter().filter(|f| src[*f].lang == Lang::C).map(|f| (f, std::iter::once(0).chain(src[f].text.match_indices('\n').map(|x| x.0 + 1)).collect())).collect();
    for e in &mut g.edges { let Some(st) = starts.get(&e.file) else { continue }; let t = &g.funcs[e.to]; let mac = t.sig.starts_with('#');
        if b.uses(e.file, e.line) == Some(false) || b.uses(t.file, t.line) == Some(false) { e.off = true; continue }
        // inside a macro body the names are looked up where the macro is used, not here
        if e.from.is_some_and(|x| g.funcs[x].sig.starts_with('#')) { continue }
        if want.contains(&t.name) { match b.force(e.file, e.line, &t.name) {
            Force::This(at, params, body) => { let here = at.is_some_and(|(f, l)| f == t.file && l == t.line); if mac && !here || !mac && (params.is_none() || e.call) && !used(body, &t.name) { e.off = true; continue } }
            Force::None => if mac { e.off = true; continue }, Force::Unknown => {} } }
        // every place of the name on this line stands in an argument that the macro around it drops
        let (Some(tree), Some(s)) = (&src[e.file].tree, st.get(e.line - 1)) else { continue }; let l = src[e.file].text[*s..].lines().next().unwrap_or(""); let mut any = false;
        let all = l.match_indices(&t.name).filter_map(|(c, _)| tree.root_node().descendant_for_byte_range(s + c, s + c + t.name.len())).filter(|n| n.kind().ends_with("identifier") && src[e.file].text[n.byte_range()] == t.name).all(|n| { any = true; let (mut k, mut n) = (0, n);
            while let Some(p) = n.parent() { if p.kind() == "argument_list" { let i = kids(p).iter().filter(|x| x.kind() != "comment").position(|x| x.id() == n.id()); if let (Some(i), Some(m)) = (i, p.parent().and_then(|c| fld(c, "function")).filter(|m| m.kind() == "identifier")) && let Force::This(_, Some(ps), body) = b.force(e.file, e.line, &src[e.file].text[m.byte_range()]) && let Some(q) = ps.get(i).or(ps.last()) && !used(body, if q == "..." { "__VA_ARGS__" } else { q.trim_end_matches("...").trim() }) { return true } }
                n = p; k += 1; if k > 200 { break } } false });
        if any && all { e.off = true } }
    g.open.retain(|o| src[o.file].lang != Lang::C || b.uses(o.file, o.line) != Some(false)); Some(b)
}
