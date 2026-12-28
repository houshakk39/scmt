//! Rust: collect items, then walk every body once, tracking types well enough to decide which function a call means.
use crate::graph::*;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use tree_sitter::{Node, Parser};

#[derive(Clone, PartialEq, Debug)]
enum Ty { No, Adt(usize, Vec<Ty>), Ext(String, Vec<Ty>), Param(String, Vec<Ty>), Tup(Vec<Ty>), Fun(Box<Ty>) }
use Ty::*;
fn ext(n: &str, a: Vec<Ty>) -> Ty { Ext(n.into(), a) }

#[derive(Clone, Copy, PartialEq)]
enum Owner { Free, Impl(usize), Trait(usize) }
struct Item<'a> { node: Node<'a>, file: usize, module: String, owner: Owner, parent: Option<usize>, has_self: bool }
#[derive(Default)]
struct Module<'a> { fns: HashMap<String, usize>, types: HashMap<String, usize>, uses: HashMap<String, Vec<String>>, globs: Vec<Vec<String>>, consts: HashMap<String, (Node<'a>, usize)>, subs: HashSet<String> }
struct TypeDef<'a> { name: String, module: String, file: usize, params: Vec<String>, node: Node<'a>, kind: u8, fields: HashMap<String, Node<'a>>, variants: HashMap<String, Vec<(String, Node<'a>)>>, supers: Vec<Node<'a>> }
struct Impl<'a> { ty: Node<'a>, tr: Option<Node<'a>>, node: Node<'a>, file: usize, module: String, assoc: HashMap<String, Node<'a>>, me: Ty, of: Option<usize>, of_name: String }
#[derive(Clone, PartialEq, Debug)]
enum Res { Mod(String), Fn(usize), Type(usize), Variant(usize, String), Ext(String), None }
type Scope = Vec<HashMap<String, Ty>>;
#[derive(Clone)]
struct Cx { file: usize, module: String, owner: Owner, func: Option<usize> }

/// Everything known about the project before the function bodies are read; the bodies are then read in parallel.
pub struct Known<'a> {
    src: &'a [Source], items: Vec<Item<'a>>, ids: Vec<usize>, mods: HashMap<String, Module<'a>>, types: Vec<TypeDef<'a>>, impls: Vec<Impl<'a>>,
    crates: HashMap<String, String>, methods: HashMap<(usize, String), Vec<usize>>, ext_methods: HashMap<(String, String), Vec<usize>>, ext_traits: HashMap<String, Vec<usize>>,
    by_macro: HashMap<String, Vec<usize>>, trait_fns: HashMap<(usize, String), usize>, impl_traits: HashMap<usize, Vec<usize>>, by_name: HashMap<String, Vec<usize>>, assoc: HashMap<(usize, String), (Node<'a>, usize)>,
    local_uses: HashMap<usize, Vec<(String, Vec<String>)>>, local_fns: HashMap<(usize, String), usize>, funcs: Vec<Func>,
    /// Code that exists in several versions, one per `#[cfg]`: the other versions of a function; the alias that stands in for a type; fields on which the versions of a type differ.
    twins: HashMap<usize, Vec<usize>>, stand_in: HashMap<usize, usize>, differ: HashSet<(usize, String)>
}
pub struct Rust<'a> { k: std::sync::Arc<Known<'a>>, seen: RefCell<HashMap<(String, String, u8), Option<Res>>>, busy: Cell<usize>, cycles: Cell<usize>, ready: bool, deep: Cell<usize>, cut: Cell<usize>, tys: RefCell<HashMap<usize, Ty>>, out: Graph }
impl<'a> std::ops::Deref for Rust<'a> { type Target = Known<'a>; fn deref(&self) -> &Known<'a> { &self.k } }
impl<'a> std::ops::DerefMut for Rust<'a> { fn deref_mut(&mut self) -> &mut Known<'a> { std::sync::Arc::get_mut(&mut self.k).expect("only changed before the bodies are read") } }

/// Blank out `name!` in front of macro arguments inside function bodies, so that the arguments parse as ordinary
/// tuples, arrays or blocks. Offsets stay the same. Returns the new text and which macro stood where.
/// Outside functions, `cfg_x! { items }` is read as if the items stood there without the macro.
pub fn open_macros(text: &str, parser: &mut Parser) -> (String, HashMap<usize, String>) {
    let mut s = text.as_bytes().to_vec(); let mut names = HashMap::new();
    for _ in 0..6 {
        let Some(tree) = parser.parse(&s, None) else { break };
        let mut found = vec![]; let mut around = vec![]; let mut stack = vec![(tree.root_node(), false)];
        while let Some((n, body)) = stack.pop() {
            if n.kind() == "macro_definition" { continue }
            if n.kind() == "macro_invocation" && body {
                if let (Some(m), Some(tt)) = (fld(n, "macro"), kids(n).into_iter().find(|k| k.kind() == "token_tree")) { found.push((n.start_byte(), tt.start_byte(), m.byte_range(), tt.byte_range())); }
                continue;
            }
            if n.kind() == "macro_invocation" {
                if let Some(tt) = kids(n).into_iter().find(|k| k.kind() == "token_tree") && s[tt.start_byte()] == b'{' { around.push((n.start_byte(), tt.byte_range())); }
                continue;
            }
            let b = body || n.kind() == "block"; for k in kids(n) { stack.push((k, b)); }
        }
        around.retain(|(_, tt)| only_items(&s[tt.start + 1..tt.end - 1], parser));
        if found.is_empty() && around.is_empty() { break }
        for (a, tt) in around { for c in s[a..=tt.start].iter_mut() { if *c != b'\n' { *c = b' '; } } s[tt.end - 1] = b' '; }
        for (a, b, m, tt) in found {
            let name = String::from_utf8_lossy(&s[m]).rsplit("::").next().unwrap_or("").to_string();
            for c in &mut s[a..b] { if *c != b'\n' { *c = b' '; } }
            // `x => y` arms of select!-like macros and format strings need no help; braces of json!-like macros do.
            if matches!(name.as_str(), "matches" | "assert_matches") { blank_pattern(&mut s, tt.clone()); }
            names.insert(tt.start, name);
        }
    }
    (String::from_utf8(s).unwrap_or_else(|_| text.into()), names)
}
/// Does this item stand inside a function?
fn local(mut n: Node) -> bool { while let Some(p) = n.parent() { if p.kind() == "block" { return true } n = p } false }
/// Is this macro argument nothing but ordinary items? A `static` is left alone: `thread_local!` gives it another type.
fn only_items(s: &[u8], parser: &mut Parser) -> bool {
    let Some(t) = parser.parse(s, None) else { return false }; let r = t.root_node(); let mut some = false;
    !r.has_error() && kids(r).iter().all(|k| match k.kind() {
        "function_item" | "struct_item" | "enum_item" | "union_item" | "trait_item" | "impl_item" | "type_item" | "const_item" | "mod_item" | "use_declaration" => { some = true; true }
        "macro_invocation" | "macro_definition" | "attribute_item" | "line_comment" | "block_comment" | "empty_statement" => true,
        "expression_statement" => kids(*k).iter().all(|x| x.kind() == "macro_invocation"), _ => false }) && (some || kids(r).iter().any(|k| k.kind() != "attribute_item" && !k.kind().ends_with("comment")))
}
/// matches!(x, Pattern if cond) -> (x,               cond)
fn blank_pattern(s: &mut [u8], r: std::ops::Range<usize>) {
    let (mut depth, mut comma) = (0i32, None);
    for i in r.clone() { match s[i] { b'(' | b'[' | b'{' => depth += 1, b')' | b']' | b'}' => depth -= 1, b',' if depth == 1 => { comma = Some(i); break } _ => {} } }
    let Some(c) = comma else { return };
    let end = r.end - 1; let part = String::from_utf8_lossy(&s[c + 1..end]).to_string();
    let stop = part.find(" if ").filter(|_| part.is_ascii()).map_or(end, |i| c + 1 + i + 4);
    for b in &mut s[c + 1..stop] { if *b != b'\n' { *b = b' '; } }
}

/// The names of the traits that a macro_rules body implements.
fn impls_in(t: &str) -> Vec<String> {
    let mut v = vec![]; let word = |c: char| c.is_alphanumeric() || c == '_';
    for (i, _) in t.match_indices("impl") {
        if t[..i].ends_with(word) { continue } let mut r = t[i + 4..].trim_start(); if r.starts_with(word) && t[i + 4..].starts_with(word) { continue }
        if r.starts_with('<') { let mut d = 0; let Some(e) = r.char_indices().find(|(j, c)| { match c { '<' => d += 1, '>' if !r[..*j].ends_with('-') => d -= 1, _ => {} } d == 0 }) else { continue }; r = r[e.0 + 1..].trim_start(); }
        let e = r.find(['{', ';']).unwrap_or(r.len()); let Some(k) = r[..e].find(" for ") else { continue }; let p = r[..k].split('<').next().unwrap_or(""); let n = p.rsplit("::").next().unwrap_or("").trim();
        if !n.is_empty() && n.chars().all(word) && !v.iter().any(|x| x == n) { v.push(n.to_string()) }
    } v
}
const WRAP: [&str; 14] = ["Box", "Rc", "Arc", "Ref", "RefMut", "MutexGuard", "RwLockReadGuard", "RwLockWriteGuard", "Cow", "Pin", "ManuallyDrop", "LazyLock", "LazyCell", "Peekable"];
/// Method names of the standard library that say nothing about the receiver.
const COMMON: &str = " is_file is_dir is_symlink file_type metadata file_name exists modified permissions flush try_clone as_mut_ptr is_ascii count_ones add all and any append apply as_bytes as_deref as_mut as_path as_ptr as_ref as_slice as_str borrow borrow_mut build bytes chain chars clear clone clone_from close cloned cmp collect concat contains contains_key copied copy count create default deref deref_mut display drain drop end ends_with entry enumerate eq err expect extend extension filter find finish first flush fmt fold for_each from from_str get get_mut get_or_insert_with hash id index insert into into_inner into_iter is_empty is_err is_none is_ok is_some iter iter_mut join keys kind last len lines load lock map map_err max min name new next next_back nth ok open or_insert parent parse partial_cmp path peek pop position push push_str read read_exact read_line read_to_end read_to_string recv remove replace reserve resize retain rev run seek send set size size_hint skip sort source spawn split split_at start starts_with step_by store sum swap take to_owned to_string to_vec trim truncate try_from try_into unwrap update values wait with_capacity write write_all write_fmt write_str zip ";

impl<'a> Rust<'a> {
    pub fn new(src: &'a [Source], crates: HashMap<String, String>) -> Self {
        Self::on(std::sync::Arc::new(Known { src, items: vec![], ids: vec![], mods: HashMap::new(), types: vec![], impls: vec![], crates, methods: HashMap::new(), ext_methods: HashMap::new(), ext_traits: HashMap::new(), by_macro: HashMap::new(), trait_fns: HashMap::new(), impl_traits: HashMap::new(),
            by_name: HashMap::new(), assoc: HashMap::new(), local_uses: HashMap::new(), local_fns: HashMap::new(), funcs: vec![], twins: HashMap::new(), stand_in: HashMap::new(), differ: HashSet::new() }))
    }
    fn on(k: std::sync::Arc<Known<'a>>) -> Self { Rust { k, seen: RefCell::default(), busy: Cell::new(0), cycles: Cell::new(0), ready: false, deep: Cell::new(0), cut: Cell::new(0), tys: RefCell::default(), out: Graph::default() } }
    fn t(&self, f: usize, n: Node) -> &'a str { &self.src[f].text[n.byte_range()] }

    // ---------------------------------------------------------------- items
    pub fn run(mut self) -> Graph {
        let src = self.src;
        for (f, s) in src.iter().enumerate() { if s.lang == Lang::Rust && let Some(t) = &s.tree {
            let m = module_of(&s.path); self.declare(&m); if t.root_node().has_error() { self.out.broken.push(f); }
            self.collect(t.root_node(), f, &m, Owner::Free, None);
        } }
        for i in 0..self.impls.len() {
            let (ty, tr, file, module) = { let x = &self.impls[i]; (x.ty, x.tr, x.file, x.module.clone()) };
            let cx = Cx { file, module, owner: Owner::Impl(i), func: None };
            let me = self.ty(ty, &cx);
            let of = tr.map(|t| if t.kind() == "generic_type" { fld(t, "type").unwrap_or(t) } else { t });
            if let Some(t) = of { let p = self.segs(file, t); if let Res::Type(x) = self.path(&cx, &p, true) { self.impls[i].of = Some(x); if let Adt(a, _) = me { self.impl_traits.entry(a).or_default().push(x); } } self.impls[i].of_name = p.last().cloned().unwrap_or_default(); }
            if let Adt(a, _) = me { let v: Vec<_> = self.impls[i].assoc.iter().map(|(k, n)| (k.clone(), *n)).collect(); let tn = self.impls[i].of_name.clone(); for (k, n) in v { self.assoc.entry((a, format!("{tn}::{k}"))).or_insert((n, i)); self.assoc.entry((a, k)).or_insert((n, i)); } }
            self.impls[i].me = me;
        }
        for i in 0..self.items.len() {
            let name = self.funcs[self.ids[i]].name.clone(); self.by_name.entry(name.clone()).or_default().push(i);
            match self.items[i].owner {
                Owner::Impl(k) => { if self.impls[k].tr.is_some() && self.impls[k].of.is_none() { let (id, note) = (self.ids[i], format!("implements the external trait {}, so code outside the project may call it", self.impls[k].of_name)); self.funcs[id].note = note; } match self.impls[k].me.clone() {
                    Adt(a, _) => { let inherent = self.impls[k].tr.is_none(); let v = self.methods.entry((a, name)).or_default(); if inherent { v.insert(0, i) } else { v.push(i) } }
                    Ext(n, _) => self.ext_methods.entry((n, name)).or_default().push(i),
                    Param(..) => self.ext_methods.entry(("*".into(), name)).or_default().push(i),
                    Tup(_) => self.ext_methods.entry(("()".into(), name)).or_default().push(i), _ => {} } }
                Owner::Trait(t) => { self.trait_fns.insert((t, name), i); }
                Owner::Free => {}
            }
        }
        self.find_twins();
        for (f, s) in src.iter().enumerate() { if s.lang == Lang::Rust && let Some(t) = &s.tree { let mut st = vec![t.root_node()]; while let Some(n) = st.pop() {
            if n.kind() == "macro_definition" { for name in impls_in(self.t(f, n)) { let ts: Vec<usize> = (0..self.types.len()).filter(|t| self.types[*t].kind == 2 && self.types[*t].name == name).collect(); for t in ts { for i in 0..self.items.len() { if matches!(self.items[i].owner, Owner::Trait(x) if x == t) && self.items[i].has_self { let name = self.funcs[self.ids[i]].name.clone(); let v = self.by_macro.entry(name).or_default(); if !v.contains(&i) { v.push(i) } } } } } }
            else if matches!(n.kind(), "source_file" | "mod_item" | "declaration_list") { st.extend(kids(n)) } } } }
        for k in 0..self.impls.len() { if let (Some(t), Ext(n, _)) = (self.impls[k].of, self.impls[k].me.clone()) { self.ext_traits.entry(n).or_default().push(t) } }
        for i in 0..self.items.len() {
            let id = self.ids[i]; self.funcs[id].method = self.items[i].has_self;
            if let Owner::Impl(k) = self.items[i].owner && let Some(t) = self.impls[k].of && let Some(j) = self.trait_fns.get(&(t, self.funcs[id].name.clone())) { self.funcs[id].of = Some(self.ids[*j]) }
        }
        self.ready = true; self.seen.borrow_mut().clear();
        let n = self.items.len(); let part = n.div_ceil(std::thread::available_parallelism().map_or(4, |x| x.get()) * 4).max(200); let next = std::sync::atomic::AtomicUsize::new(0); let next = &next;
        if n <= part { for i in 0..n { self.body(i); } } else {
            let mut done: Vec<(usize, Graph)> = std::thread::scope(|s| { let h: Vec<_> = (0..n.div_ceil(part).min(std::thread::available_parallelism().map_or(4, |x| x.get()))).map(|_| { let k = self.k.clone(); std::thread::Builder::new().stack_size(128 << 20).spawn_scoped(s, move || {
                let mut r = Rust::on(k); r.ready = true; let mut v = vec![];
                loop { let j = next.fetch_add(1, std::sync::atomic::Ordering::Relaxed); if j * part >= n { break v } for i in j * part..((j + 1) * part).min(n) { r.body(i); } v.push((j, std::mem::take(&mut r.out))) } }).unwrap() }).collect(); h.into_iter().flat_map(|x| x.join().unwrap()).collect() });
            done.sort_by_key(|x| x.0); for (_, g) in done { self.out.edges.extend(g.edges); self.out.open.extend(g.open); self.out.seen.extend(g.seen); }
        }
        let v: Vec<(String, Node, usize)> = self.mods.iter().flat_map(|(k, m)| m.consts.values().map(move |c| (k.clone(), c.0, c.1))).collect();
        for (m, n, file) in v { if let Some(x) = fld(n, "value") { let cx = Cx { file, module: m, owner: Owner::Free, func: None }; self.ex(x, &cx, &mut vec![HashMap::new()]); } }
        self.out.funcs = std::mem::take(&mut self.funcs); self.out
    }
    fn declare(&mut self, m: &str) {
        self.mods.entry(m.into()).or_default();
        let (k, p) = m.split_once('|').unwrap_or((m, "")); if p.is_empty() { return }
        let (up, last) = p.rsplit_once("::").unwrap_or(("", p)); let up = format!("{k}|{up}"); self.declare(&up);
        self.mods.get_mut(&up).unwrap().subs.insert(last.into());
    }
    fn collect(&mut self, n: Node<'a>, f: usize, m: &str, owner: Owner, parent: Option<usize>) {
        for k in kids(n) {
            let name = fld(k, "name").map(|x| self.t(f, x).to_string()).unwrap_or_default();
            match k.kind() {
                "mod_item" => if let Some(b) = fld(k, "body") { let s = sub(m, &name); self.declare(&s); self.collect(b, f, &s, Owner::Free, None); },
                "function_item" | "function_signature_item" => {
                    let i = self.items.len(); let line = fld(k, "name").map_or(row(k), row);
                    let has_self = fld(k, "parameters").is_some_and(|p| kids(p).iter().any(|x| x.kind() == "self_parameter"));
                    let sig = &self.src[f].text[k.start_byte()..fld(k, "body").map_or(k.end_byte(), |b| b.start_byte())];
                    let of = match owner { Owner::Impl(x) => { let ty = self.impls[x].ty; self.t(f, ty).split('<').next().unwrap_or("").trim_start_matches('&').to_string() + "::" } Owner::Trait(x) => self.types[x].name.clone() + "::", Owner::Free => String::new() };
                    let id = self.funcs.len(); self.ids.push(id);
                    let x = Func { file: f, qual: of + &name, name: name.clone(), line, start: row(k), end: k.end_position().row + 1, sig: squeeze(sig, 160), doc: doc_above(&self.src[f].text, k.start_byte()), bytes: (k.start_byte(), k.end_byte()), ..Default::default() }; self.funcs.push(x);
                    self.items.push(Item { node: k, file: f, module: m.into(), owner, parent, has_self });
                    match (owner, parent) { (_, Some(p)) => { self.local_fns.insert((p, name), i); } (Owner::Free, _) => { self.mods.get_mut(m).unwrap().fns.insert(name, i); } _ => {} }
                    if let Some(b) = fld(k, "body") { self.inner(b, f, m, i); }
                }
                "impl_item" => if let Some(ty) = fld(k, "type") {
                    let mut assoc = HashMap::new();
                    if let Some(b) = fld(k, "body") { for x in kids(b) { if x.kind() == "type_item" && let (Some(a), Some(v)) = (fld(x, "name"), fld(x, "type")) { assoc.insert(self.t(f, a).to_string(), v); } } }
                    let i = self.impls.len(); self.impls.push(Impl { ty, tr: fld(k, "trait"), node: k, file: f, module: m.into(), assoc, me: No, of: None, of_name: String::new() });
                    if let Some(b) = fld(k, "body") { self.collect(b, f, m, Owner::Impl(i), None); }
                },
                "struct_item" | "enum_item" | "union_item" | "trait_item" | "type_item" if owner == Owner::Free => {
                    let kind = match k.kind() { "trait_item" => 2, "type_item" => 1, "enum_item" => 3, _ => 0 };
                    let mut d = TypeDef { name: name.clone(), module: m.into(), file: f, params: self.param_names(f, k), node: k, kind, fields: HashMap::new(), variants: HashMap::new(), supers: vec![] };
                    if kind == 0 && let Some(b) = fld(k, "body") { d.fields = self.fields(f, b).into_iter().collect(); }
                    if kind == 3 && let Some(b) = fld(k, "body") { for v in kids(b) { if v.kind() == "enum_variant" && let Some(vn) = fld(v, "name") { let fs = fld(v, "body").map(|b| self.fields(f, b)).unwrap_or_default(); d.variants.insert(self.t(f, vn).into(), fs); } } }
                    if kind == 2 && let Some(b) = fld(k, "bounds") { d.supers = kids(b); }
                    self.out.types.push(Func { file: f, name: name.clone(), qual: name.clone(), line: fld(k, "name").map_or(row(k), row), start: row(k), end: k.end_position().row + 1, sig: squeeze(self.t(f, k).split(['{', ';']).next().unwrap_or(""), 160), doc: doc_above(&self.src[f].text, k.start_byte()), bytes: (k.start_byte(), k.end_byte()), ..Default::default() });
                    let old = self.mods[m].types.get(&name).copied().filter(|o| self.types[*o].file == f && !local(self.types[*o].node)); let real = |k: u8| k == 0 || k == 3;
                    if let Some(o) = old && real(kind) && real(self.types[o].kind) { self.merge(o, d); continue }
                    let id = self.types.len(); self.types.push(d);
                    match old {
                        Some(o) if kind == 1 && real(self.types[o].kind) => { self.stand_in.insert(o, id); continue }
                        Some(o) if real(kind) && self.types[o].kind == 1 => { self.stand_in.insert(id, o); } _ => {} }
                    self.mods.get_mut(m).unwrap().types.insert(name, id);
                    if kind == 2 && let Some(b) = fld(k, "body") { self.collect(b, f, m, Owner::Trait(id), None); }
                }
                "const_item" | "static_item" if owner == Owner::Free => { self.mods.get_mut(m).unwrap().consts.insert(name, (k, f)); }
                "use_declaration" => if let Some(a) = fld(k, "argument") { let mut v = vec![]; self.uses(f, a, &[], &mut v); let md = self.mods.get_mut(m).unwrap(); for (n, p) in v { if n == "*" { md.globs.push(p) } else { md.uses.insert(n, p); } } },
                "foreign_mod_item" | "declaration_list" => self.collect(k, f, m, owner, parent),
                "macro_invocation" | "expression_statement" => {}
                _ => {}
            }
        }
    }
    /// A second version of the same type: what only one version has is added, what differs is not known.
    fn merge(&mut self, o: usize, d: TypeDef<'a>) {
        let same = |s: &Self, a: Node, b: Node| s.t(d.file, a).split_whitespace().eq(s.t(d.file, b).split_whitespace());
        for (n, x) in d.fields {
            if self.differ.contains(&(o, n.clone())) { continue }
            match self.types[o].fields.get(&n).copied() { Some(y) if !same(self, x, y) => { self.types[o].fields.remove(&n); self.differ.insert((o, n)); } _ => { self.types[o].fields.insert(n, x); } }
        }
        for (n, v) in d.variants {
            let Some(w) = self.types[o].variants.get(&n).cloned() else { self.types[o].variants.insert(n, v); continue };
            let both = w.into_iter().filter(|(k, y)| v.iter().any(|(j, x)| j == k && same(self, *x, *y))).collect(); self.types[o].variants.insert(n, both);
        }
    }
    /// Functions that exist in several versions: same file, module, name, and for methods the same `impl` line.
    fn find_twins(&mut self) {
        let mut by: HashMap<(usize, String, String, String), Vec<usize>> = HashMap::new();
        for (i, x) in self.items.iter().enumerate() {
            if x.parent.is_some() || local(x.node) { continue }
            let of = match x.owner { Owner::Free => String::new(), Owner::Trait(_) => continue, Owner::Impl(k) => { let m = &self.impls[k]; if m.me == No { continue } format!("{:?} {} {}", m.me, m.tr.map_or("", |t| self.t(m.file, t)), self.t(m.file, m.ty)) } };
            by.entry((x.file, x.module.clone(), of, self.funcs[self.ids[i]].name.clone())).or_default().push(i);
        }
        for v in by.into_values().filter(|v| v.len() > 1) { for i in &v { self.twins.insert(*i, v.iter().copied().filter(|j| j != i).collect()); } }
        for (t, a) in self.stand_in.clone() { if let Adt(b, _) = self.alias(a) && b != t {
            let more: Vec<(usize, usize)> = self.methods.iter().filter(|(k, _)| k.0 == t).filter_map(|(k, v)| Some((v[0], self.methods.get(&(b, k.1.clone()))?[0]))).collect();
            for (i, j) in more { let mut all = vec![j]; all.extend(self.twins.get(&j).into_iter().flatten()); self.twins.entry(i).or_default().extend(all); }
        } }
    }
    /// Items declared inside a function body.
    fn inner(&mut self, n: Node<'a>, f: usize, m: &str, i: usize) {
        for k in kids(n) { match k.kind() {
            "function_item" => { let mut c = n.walk(); let only = n.named_children(&mut c).any(|x| x == k); if only { self.one(k, f, m, i); } }
            "use_declaration" => if let Some(a) = fld(k, "argument") { let mut v = vec![]; self.uses(f, a, &[], &mut v); self.local_uses.entry(i).or_default().extend(v); },
            "impl_item" | "struct_item" | "enum_item" | "trait_item" => { self.wrap(k, f, m); }
            _ => self.inner(k, f, m, i),
        } }
    }
    fn one(&mut self, k: Node<'a>, f: usize, m: &str, parent: usize) {
        let i = self.items.len(); let name = fld(k, "name").map(|x| self.t(f, x).to_string()).unwrap_or_default();
        let sig = &self.src[f].text[k.start_byte()..fld(k, "body").map_or(k.end_byte(), |b| b.start_byte())];
        let up = self.funcs[self.ids[parent]].qual.clone(); let id = self.funcs.len(); self.ids.push(id);
        let x = Func { file: f, qual: format!("{up}::{name}"), name: name.clone(), line: fld(k, "name").map_or(row(k), row), start: row(k), end: k.end_position().row + 1, sig: squeeze(sig, 160), doc: doc_above(&self.src[f].text, k.start_byte()), bytes: (k.start_byte(), k.end_byte()), ..Default::default() }; self.funcs.push(x);
        let x = Item { node: k, file: f, module: m.into(), owner: self.items[parent].owner, parent: Some(parent), has_self: false }; self.items.push(x); self.local_fns.insert((parent, name), i);
        if let Some(b) = fld(k, "body") { self.inner(b, f, m, i); }
    }
    fn wrap(&mut self, k: Node<'a>, f: usize, m: &str) { // a local type or impl: treat it like one of the module
        if let Some(p) = k.parent() { let before = self.items.len(); let _ = before; self.collect_one(p, k, f, m); }
    }
    fn collect_one(&mut self, _p: Node<'a>, k: Node<'a>, f: usize, m: &str) {
        let name = fld(k, "name").map(|x| self.t(f, x).to_string()).unwrap_or_default();
        if k.kind() == "impl_item" { if let Some(ty) = fld(k, "type") {
            let i = self.impls.len(); self.impls.push(Impl { ty, tr: fld(k, "trait"), node: k, file: f, module: m.into(), assoc: HashMap::new(), me: No, of: None, of_name: String::new() });
            if let Some(b) = fld(k, "body") { self.collect(b, f, m, Owner::Impl(i), None); } } return }
        let kind = match k.kind() { "trait_item" => 2, "enum_item" => 3, _ => 0 }; let id = self.types.len();
        let mut d = TypeDef { name: name.clone(), module: m.into(), file: f, params: self.param_names(f, k), node: k, kind, fields: HashMap::new(), variants: HashMap::new(), supers: vec![] };
        if kind == 0 && let Some(b) = fld(k, "body") { d.fields = self.fields(f, b).into_iter().collect(); }
        self.types.push(d); self.mods.get_mut(m).unwrap().types.entry(name).or_insert(id);
        if kind == 2 && let Some(b) = fld(k, "body") { self.collect(b, f, m, Owner::Trait(id), None); }
    }
    fn param_names(&self, f: usize, n: Node) -> Vec<String> {
        fld(n, "type_parameters").map(|p| kids(p).into_iter().filter_map(|x| match x.kind() { "type_identifier" => Some(self.t(f, x).into()), "type_parameter" | "constrained_type_parameter" | "optional_type_parameter" => fld(x, "name").or(fld(x, "left")).map(|y| self.t(f, y).to_string()).filter(|y| !y.starts_with('\'')), _ => None }).collect()).unwrap_or_default()
    }
    fn fields(&self, f: usize, b: Node<'a>) -> Vec<(String, Node<'a>)> {
        if b.kind() == "ordered_field_declaration_list" { return kids(b).into_iter().filter(|x| !matches!(x.kind(), "visibility_modifier" | "attribute_item" | "line_comment" | "block_comment")).enumerate().map(|(i, x)| (i.to_string(), x)).collect() }
        kids(b).into_iter().filter(|x| x.kind() == "field_declaration").filter_map(|x| Some((self.t(f, fld(x, "name")?).to_string(), fld(x, "type")?))).collect()
    }
    fn uses(&self, f: usize, n: Node, pre: &[String], out: &mut Vec<(String, Vec<String>)>) {
        let join = |n: Node| { let mut p = pre.to_vec(); p.extend(self.segs(f, n)); p };
        match n.kind() {
            "use_list" => for k in kids(n) { self.uses(f, k, pre, out) },
            "scoped_use_list" => { let p = fld(n, "path").map_or(pre.to_vec(), join); if let Some(l) = fld(n, "list") { self.uses(f, l, &p, out) } }
            "use_as_clause" => if let (Some(p), Some(a)) = (fld(n, "path"), fld(n, "alias")) { out.push((self.t(f, a).into(), join(p))) },
            "use_wildcard" => out.push(("*".into(), kids(n).first().map_or(pre.to_vec(), |k| join(*k)))),
            "self" => if let Some(l) = pre.last() { out.push((l.clone(), pre.to_vec())) },
            _ => { let p = join(n); if let Some(l) = p.last().cloned() { out.push((l, p)) } }
        }
    }
    fn segs(&self, f: usize, n: Node) -> Vec<String> {
        match n.kind() {
            "scoped_identifier" | "scoped_type_identifier" => { let mut v = fld(n, "path").map(|p| self.segs(f, p)).unwrap_or_default(); if let Some(x) = fld(n, "name") { v.push(self.t(f, x).into()) } v }
            "generic_type" => fld(n, "type").map(|t| self.segs(f, t)).unwrap_or_default(),
            "generic_function" => fld(n, "function").map(|t| self.segs(f, t)).unwrap_or_default(),
            "bracketed_type" => kids(n).first().map(|k| self.segs(f, *k)).unwrap_or_default(),
            "qualified_type" => fld(n, "type").map(|t| self.segs(f, t)).unwrap_or_default(),
            _ => vec![self.t(f, n).trim_start_matches("r#").to_string()],
        }
    }

    // ---------------------------------------------------------------- names
    fn path(&self, cx: &Cx, p: &[String], want_type: bool) -> Res { self.path_in(cx, &cx.module, p, want_type, 0) }
    fn path_in(&self, cx: &Cx, m: &str, p: &[String], wt: bool, depth: usize) -> Res {
        if depth > 12 || p.is_empty() { return Res::None }
        let krate = m.split('|').next().unwrap_or("");
        let mut at = match p[0].as_str() {
            "crate" | "$crate" => Res::Mod(format!("{krate}|")), "self" => Res::Mod(m.into()), "super" => Res::Mod(up(m)), "" => Res::None,
            "Self" => match cx.owner { Owner::Impl(i) => match &self.impls[i].me { Adt(a, _) => Res::Type(*a), Ext(n, _) => Res::Ext(n.clone()), _ => Res::None }, Owner::Trait(t) => Res::Type(t), _ => Res::None },
            s => self.name(cx, m, s, p.len() > 1, wt || p.len() > 1, depth),
        };
        for (i, s) in p.iter().enumerate().skip(1) {
            let last = i + 1 == p.len();
            at = match at {
                Res::Mod(x) if s == "super" => Res::Mod(up(&x)), Res::Mod(x) if s == "self" => Res::Mod(x),
                Res::Mod(x) => self.name(&Cx { func: None, module: x.clone(), ..cx.clone() }, &x, s, !last, wt || !last, depth + 1),
                Res::Type(t) => { let d = &self.types[t]; if d.kind == 1 { match self.alias(t) { Adt(a, _) => { if self.types[a].variants.contains_key(s) { Res::Variant(a, s.clone()) } else { self.assoc_fn(a, s) } } _ => Res::None } } else if d.variants.contains_key(s) { Res::Variant(t, s.clone()) } else { self.assoc_fn(t, s) } }
                Res::Ext(n) => { if last && let Some(i) = self.ext_fn(&n, s) { Res::Fn(i) } else { Res::Ext(s.clone()) } }
                x => { let _ = x; Res::None }
            };
        }
        at
    }
    fn alias(&self, t: usize) -> Ty { let d = &self.types[t]; let cx = Cx { file: d.file, module: d.module.clone(), owner: Owner::Free, func: None }; fld(d.node, "type").map_or(No, |n| self.ty(n, &cx)) }
    fn assoc_fn(&self, t: usize, s: &str) -> Res {
        if let Some(v) = self.methods.get(&(t, s.into())) { return Res::Fn(v[0]) }
        if let Some(i) = self.trait_fn(t, s, 0) { return Res::Fn(i) }
        for tr in self.impl_traits.get(&t).into_iter().flatten() { if let Some(i) = self.trait_fn(*tr, s, 0) { return Res::Fn(i) } }
        if let Some(a) = self.stand_in.get(&t) && let Adt(b, _) = self.alias(*a) && b != t && !self.stand_in.contains_key(&b) { return self.assoc_fn(b, s) }
        Res::None
    }
    fn ext_fn(&self, n: &str, s: &str) -> Option<usize> { self.ext_methods.get(&(n.to_string(), s.to_string())).map(|v| v[0]).or_else(|| self.ext_traits.get(n)?.iter().find_map(|t| self.trait_fn(*t, s, 0))) }
    fn trait_fn(&self, t: usize, s: &str, d: usize) -> Option<usize> {
        if d > 6 { return None }
        if let Some(i) = self.trait_fns.get(&(t, s.to_string())) { return Some(*i) }
        let def = &self.types[t]; let cx = Cx { file: def.file, module: def.module.clone(), owner: Owner::Free, func: None };
        def.supers.iter().filter_map(|b| match self.path(&cx, &self.segs(def.file, *b), true) { Res::Type(x) if x != t => self.trait_fn(x, s, d + 1), _ => None }).next()
    }
    fn name(&self, cx: &Cx, m: &str, s: &str, want_mod: bool, want_type: bool, depth: usize) -> Res {
        if depth > 12 { return Res::None }
        let s = s.trim_start_matches("r#");
        if m == cx.module { let mut f = cx.func; while let Some(i) = f {
            if !want_type && let Some(x) = self.local_fns.get(&(i, s.into())) { return Res::Fn(*x) }
            for (n, p) in self.local_uses.get(&i).into_iter().flatten() {
                let c = Cx { func: None, ..cx.clone() };
                if n == s && !(p.len() == 1 && p[0] == s) { let r = self.path_in(&c, m, p, want_type, depth + 1); if r != Res::None { return r } }
                if n == "*" { let mut q = p.clone(); q.push(s.into()); let r = self.path_in(&c, m, &q, want_type, depth + 1); if !matches!(r, Res::None | Res::Ext(_)) { return r } }
            }
            f = self.items[i].parent;
        } }
        // results of whole modules are kept; None in the table = being worked out, so a cycle of globs ends here
        let key = (m.to_string(), s.to_string(), want_mod as u8 * 2 + want_type as u8);
        // (what was cut short by a cycle is not kept, or the answer would depend on which name was asked first)
        if let Some(r) = self.seen.borrow().get(&key) { return r.clone().unwrap_or_else(|| { self.cycles.set(self.cycles.get() + 1); Res::None }) }
        self.seen.borrow_mut().insert(key.clone(), None); let c = self.cycles.get(); self.busy.set(self.busy.get() + 1);
        let r = self.name_in(cx, m, s, want_mod, want_type, depth);
        self.busy.set(self.busy.get() - 1); if self.busy.get() == 0 || c == self.cycles.get() || r != Res::None { self.seen.borrow_mut().insert(key, Some(r.clone())); } else { self.seen.borrow_mut().remove(&key); } r
    }
    fn name_in(&self, cx: &Cx, m: &str, s: &str, want_mod: bool, want_type: bool, depth: usize) -> Res {
        let Some(md) = self.mods.get(m) else { return Res::None };
        let own = |md: &Module| -> Res {
            if !want_type && let Some(i) = md.fns.get(s) { return Res::Fn(*i) }
            if want_mod && md.subs.contains(s) { return Res::Mod(sub(m, s)) }
            if let Some(i) = md.types.get(s) { return Res::Type(*i) }
            // `mod optimize; use optimize::optimize;`: as a value the name is the function
            if md.subs.contains(s) && (want_mod || md.uses.get(s).is_none_or(|p| p.len() < 2)) { return Res::Mod(sub(m, s)) }
            Res::None };
        let r = own(md); if r != Res::None { return r }
        if let Some(p) = md.uses.get(s) && !(p.len() == 1 && p[0] == s) {
            let c = Cx { func: None, module: m.into(), owner: Owner::Free, file: cx.file };
            let r = self.path_in(&c, m, p, want_type, depth + 1);
            return if r == Res::None { Res::Ext(p.last().unwrap().clone()) } else { r };
        }
        if let Some(d) = self.crates.get(s) { return Res::Mod(format!("{d}|")) }
        for g in &md.globs {
            let c = Cx { func: None, module: m.into(), owner: Owner::Free, file: cx.file };
            let mut q = g.clone(); q.push(s.into()); if g.iter().all(|x| x == "self") { continue }
            let r = self.path_in(&c, m, &q, want_type, depth + 1); if !matches!(r, Res::None | Res::Ext(_)) { return r }
        }
        if want_type || want_mod { Res::Ext(s.into()) } else { Res::None }
    }

    // ---------------------------------------------------------------- types
    fn generic(&self, cx: &Cx, s: &str) -> Option<Ty> {
        let mut nodes = vec![]; let mut f = cx.func;
        while let Some(i) = f { nodes.push((self.items[i].node, self.items[i].file)); f = self.items[i].parent; }
        match cx.owner { Owner::Impl(i) => nodes.push((self.impls[i].node, self.impls[i].file)), Owner::Trait(t) => nodes.push((self.types[t].node, self.types[t].file)), _ => {} }
        for (n, file) in nodes { if self.param_names(file, n).iter().any(|x| x == s) { return Some(Param(s.into(), self.bounds(n, file, s, cx))) } }
        None
    }
    fn bounds(&self, n: Node<'a>, f: usize, s: &str, cx: &Cx) -> Vec<Ty> {
        let mut v = vec![];
        if let Some(p) = fld(n, "type_parameters") { for x in kids(p) { if fld(x, "name").or(fld(x, "left")).is_some_and(|y| self.t(f, y) == s) && let Some(b) = fld(x, "bounds") { v.extend(kids(b)); } } }
        for w in kids(n) { if w.kind() == "where_clause" { for p in kids(w) { if fld(p, "left").is_some_and(|l| self.t(f, l) == s) && let Some(b) = fld(p, "bounds") { v.extend(kids(b)); } } } }
        v.into_iter().filter(|b| b.kind() != "lifetime").map(|b| self.bound(b, &Cx { file: f, ..cx.clone() })).filter(|t| *t != No).collect()
    }
    fn bound(&self, b: Node<'a>, cx: &Cx) -> Ty {
        let f = cx.file;
        match b.kind() {
            "function_type" => Fun(Box::new(fld(b, "return_type").map_or(No, |r| self.ty(r, cx)))),
            "higher_ranked_trait_bound" => fld(b, "type").map_or(No, |t| self.bound(t, cx)),
            "generic_type" => {
                let p = self.segs(f, b); let l = p.last().cloned().unwrap_or_default();
                if matches!(l.as_str(), "Iterator" | "IntoIterator" | "DoubleEndedIterator" | "ExactSizeIterator") { let item = fld(b, "type_arguments").and_then(|a| kids(a).into_iter().find(|x| x.kind() == "type_binding")).and_then(|x| fld(x, "type")).map_or(No, |t| self.ty(t, cx)); return ext("Iter", vec![item]) }
                if matches!(l.as_str(), "AsRef" | "Borrow" | "Into" | "Deref") { return ext(&l, vec![]) }
                match self.path(cx, &p, true) { Res::Type(t) => Adt(t, vec![]), _ => ext(&l, vec![]) }
            }
            "removed_trait_bound" | "lifetime" => No,
            "dynamic_type" | "abstract_type" => fld(b, "trait").map_or(No, |t| self.bound(t, cx)),
            "bounded_type" => kids(b).into_iter().map(|k| self.bound(k, cx)).find(|x| *x != No).unwrap_or(No),
            _ => { let p = self.segs(f, b); match self.path(cx, &p, true) { Res::Type(t) => Adt(t, vec![]), _ => ext(p.last().map_or("", |x| x), vec![]) } }
        }
    }
    fn ty(&self, n: Node<'a>, cx: &Cx) -> Ty {
        // types may refer to themselves through aliases, bounds and associated types
        if let Some(t) = self.tys.borrow().get(&n.id()) { return t.clone() }
        if self.deep.get() > 24 { self.cut.set(self.cut.get() + 1); return No }
        let c = self.cut.get(); self.deep.set(self.deep.get() + 1); let t = trim(self.ty_(n, cx), 5); self.deep.set(self.deep.get() - 1);
        if self.ready && (self.deep.get() == 0 || c == self.cut.get()) { self.tys.borrow_mut().insert(n.id(), t.clone()); } t
    }
    fn ty_(&self, n: Node<'a>, cx: &Cx) -> Ty {
        let f = cx.file;
        match n.kind() {
            "reference_type" | "pointer_type" => fld(n, "type").map_or(No, |t| self.ty(t, cx)),
            "primitive_type" => ext(self.t(f, n), vec![]),
            "tuple_type" if kids(n).len() == 1 && !self.t(f, n).trim_end_matches([')', ' ', '\n']).ends_with(',') => self.ty(kids(n)[0], cx),
            "tuple_type" => Tup(kids(n).into_iter().map(|k| self.ty(k, cx)).collect()), "unit_type" => Tup(vec![]),
            "array_type" => ext("Vec", vec![fld(n, "element").map_or(No, |t| self.ty(t, cx))]),
            "function_type" => self.bound(n, cx),
            "abstract_type" | "dynamic_type" => { let b = fld(n, "trait").map_or(No, |t| if t.kind() == "bounded_type" { kids(t).into_iter().map(|k| self.bound(k, cx)).find(|x| *x != No).unwrap_or(No) } else { self.bound(t, cx) }); match b { Fun(_) => b, Ext(ref n, _) if n == "Iter" => b, x => Param("impl".into(), vec![x]) } }
            "bounded_type" => kids(n).into_iter().map(|k| self.bound(k, cx)).find(|x| *x != No).unwrap_or(No),
            "generic_type" => { let args: Vec<Ty> = fld(n, "type_arguments").map(|a| kids(a).into_iter().filter(|k| k.kind() != "lifetime").map(|k| self.ty(k, cx)).collect()).unwrap_or_default(); let p = self.segs(f, n); self.named(cx, &p, args) }
            "type_identifier" | "scoped_type_identifier" | "identifier" | "scoped_identifier" => {
                if n.kind() == "type_identifier" && let Some(g) = self.generic(cx, self.t(f, n)) { return g }
                if n.kind().starts_with("scoped") && let (Some(p), Some(nm)) = (fld(n, "path"), fld(n, "name")) {
                    let (who, what) = (self.segs(f, p), self.t(f, nm).to_string());
                    let base = if who.len() == 1 && who[0] == "Self" { self.me(cx) } else if who.len() == 1 { self.generic(cx, &who[0]).unwrap_or(No) } else { No };
                    if let Adt(a, _) = &base { if let Owner::Impl(i) = cx.owner && let Some(t) = self.impls[i].assoc.get(&what) { return self.ty(*t, cx) } if let Some(x) = self.assoc_ty(*a, &what) { return x } }
                    if let Param(..) = base { return No }
                }
                let p = self.segs(f, n); if p.len() == 1 && p[0] == "Self" { return self.me(cx) } self.named(cx, &p, vec![])
            }
            _ => No,
        }
    }
    fn assoc_ty(&self, a: usize, what: &str) -> Option<Ty> { let (n, i) = self.assoc.get(&(a, what.to_string()))?; let x = &self.impls[*i]; Some(self.ty(*n, &Cx { file: x.file, module: x.module.clone(), owner: Owner::Impl(*i), func: None })) }
    fn me(&self, cx: &Cx) -> Ty { match cx.owner { Owner::Impl(i) => self.impls[i].me.clone(), Owner::Trait(t) => Param("Self".into(), vec![Adt(t, vec![])]), _ => No } }
    fn named(&self, cx: &Cx, p: &[String], mut args: Vec<Ty>) -> Ty {
        match self.path(cx, p, true) {
            Res::Type(t) if self.types[t].kind == 1 => { let a = self.alias(t); let ps = &self.types[t].params; let m: HashMap<String, Ty> = ps.iter().cloned().zip(args).collect(); let d = &self.types[t]; if a == No { return No }
                // an alias like Result<T> = std::result::Result<T, Error>: its parameters appear by name
                let c = Cx { file: d.file, module: d.module.clone(), owner: Owner::Free, func: None }; fld(d.node, "type").map_or(No, |n| self.ty_sub(n, &c, &m)) }
            Res::Type(t) => Adt(t, args),
            Res::Ext(n) => { if WRAP.contains(&n.as_str()) && !args.is_empty() { return args.swap_remove(0) } ext(match n.as_str() { "String" | "OsString" | "OsStr" => "str", "PathBuf" => "Path", "VecDeque" | "BinaryHeap" => "Vec", "BTreeMap" | "IndexMap" => "HashMap", "BTreeSet" => "HashSet", x => x }, args) }
            _ => No,
        }
    }
    fn ty_sub(&self, n: Node<'a>, cx: &Cx, m: &HashMap<String, Ty>) -> Ty {
        if n.kind() == "type_identifier" && let Some(t) = m.get(self.t(cx.file, n)) { return t.clone() }
        if n.kind() == "generic_type" { let args = fld(n, "type_arguments").map(|a| kids(a).into_iter().filter(|k| k.kind() != "lifetime").map(|k| self.ty_sub(k, cx, m)).collect()).unwrap_or_default(); return self.named(cx, &self.segs(cx.file, n), args) }
        self.ty(n, cx)
    }
    fn subst(t: &Ty, m: &HashMap<String, Ty>) -> Ty {
        match t { Param(n, _) if m.contains_key(n) => m[n].clone(), Adt(i, a) => Adt(*i, a.iter().map(|x| Self::subst(x, m)).collect()), Ext(n, a) => Ext(n.clone(), a.iter().map(|x| Self::subst(x, m)).collect()), Tup(a) => Tup(a.iter().map(|x| Self::subst(x, m)).collect()), Fun(r) => Fun(Box::new(Self::subst(r, m))), x => x.clone() }
    }
    /// What the generic parameters of an impl stand for, given the actual receiver.
    fn unify(p: &Ty, a: &Ty, m: &mut HashMap<String, Ty>) {
        match (p, a) { (Param(n, _), x) if *x != No && n != "impl" && n != "Self" => { m.entry(n.clone()).or_insert(x.clone()); } (Adt(i, x), Adt(j, y)) if i == j => for (p, q) in x.iter().zip(y) { Self::unify(p, q, m) }, (Ext(i, x), Ext(j, y)) if i == j => for (p, q) in x.iter().zip(y) { Self::unify(p, q, m) }, (Tup(x), Tup(y)) => for (p, q) in x.iter().zip(y) { Self::unify(p, q, m) }, (Fun(x), Fun(y)) => Self::unify(x, y, m), _ => {} }
    }
    fn cx_of(&self, i: usize) -> Cx { let x = &self.items[i]; Cx { file: x.file, module: x.module.clone(), owner: x.owner, func: Some(i) } }
    /// `turbo` is the type written in `f::<X>()`. A type parameter of the function that nothing fixes is named `?T`: not known here.
    fn ret(&self, i: usize, recv: Option<&Ty>, args: &[Ty], turbo: Option<Ty>) -> Ty {
        let it = &self.items[i]; let cx = self.cx_of(i); let gives = |i: usize| fld(self.items[i].node, "return_type").map(|r| self.t(self.items[i].file, r));
        if self.twins.get(&i).is_some_and(|v| v.iter().any(|j| gives(*j) != gives(i))) { return No }
        let Some(r) = fld(it.node, "return_type") else { return Tup(vec![]) };
        let t = self.ty(r, &cx); let mut m = HashMap::new(); let own = self.param_names(it.file, it.node);
        if let (Some(x), Some(q)) = (turbo, own.first()) && x != No { m.insert(q.clone(), x); }
        if let Some(rv) = recv { match it.owner { Owner::Impl(k) => Self::unify(&self.impls[k].me, rv, &mut m), Owner::Trait(_) => { m.insert("Self".into(), rv.clone()); } _ => {} } }
        if let Some(p) = fld(it.node, "parameters") { for (k, a) in kids(p).into_iter().filter(|k| k.kind() == "parameter").zip(args) { if let Some(pt) = fld(k, "type") { let pt = self.ty(pt, &cx); Self::unify(&pt, a, &mut m); if let Param(n, b) = &pt && let (Some(Fun(r)), Fun(ar)) = (b.first(), a) { let _ = n; Self::unify(r, ar, &mut m); } } } }
        for q in own { if !m.contains_key(&q) && let Some(Param(_, b)) = self.generic(&cx, &q) { m.insert(q.clone(), Param(format!("?{q}"), b)); } }
        if m.is_empty() { t } else { Self::subst(&t, &m) }
    }
    fn field(&self, t: &Ty, name: &str) -> Ty { if self.deep.get() > 24 { return No } self.deep.set(self.deep.get() + 1); let r = self.field_(t, name); self.deep.set(self.deep.get() - 1); r }
    fn field_(&self, t: &Ty, name: &str) -> Ty {
        match t {
            Tup(v) => name.parse::<usize>().ok().and_then(|i| v.get(i).cloned()).unwrap_or(No),
            Adt(i, args) => { let d = &self.types[*i]; if let Some(n) = d.fields.get(name) { return self.typed(*i, *n, args) }
                if let Some(x) = self.assoc_ty(*i, "Deref::Target") { return self.field(&x, name) } No }
            _ => No,
        }
    }
    /// A type written inside the definition of type `i`, with its parameters filled in.
    fn typed(&self, i: usize, n: Node<'a>, args: &[Ty]) -> Ty {
        let d = &self.types[i]; let cx = Cx { file: d.file, module: d.module.clone(), owner: Owner::Free, func: None };
        let m: HashMap<String, Ty> = d.params.iter().enumerate().map(|(k, p)| (p.clone(), args.get(k).cloned().filter(|a| *a != No).unwrap_or_else(|| Param(p.clone(), self.bounds(d.node, d.file, p, &cx))))).collect();
        self.deep(n, &cx, &m)
    }
    fn deep(&self, n: Node<'a>, cx: &Cx, m: &HashMap<String, Ty>) -> Ty {
        match n.kind() {
            "type_identifier" | "generic_type" => self.ty_deep(n, cx, m),
            "reference_type" | "pointer_type" => fld(n, "type").map_or(No, |t| self.deep(t, cx, m)),
            "tuple_type" => Tup(kids(n).into_iter().map(|k| self.deep(k, cx, m)).collect()),
            "array_type" => ext("Vec", vec![fld(n, "element").map_or(No, |t| self.deep(t, cx, m))]),
            _ => self.ty(n, cx),
        }
    }
    fn ty_deep(&self, n: Node<'a>, cx: &Cx, m: &HashMap<String, Ty>) -> Ty {
        if n.kind() == "type_identifier" { return m.get(self.t(cx.file, n)).cloned().unwrap_or_else(|| self.ty(n, cx)) }
        let args = fld(n, "type_arguments").map(|a| kids(a).into_iter().filter(|k| k.kind() != "lifetime").map(|k| self.deep(k, cx, m)).collect()).unwrap_or_default(); self.named(cx, &self.segs(cx.file, n), args)
    }

    // ---------------------------------------------------------------- methods
    /// Some(functions) when the type decides it (possibly none of ours), None when the type is unknown.
    /// A trait that a macro implements (`impl Read<$t> for W` in a macro_rules body) may belong to any type.
    fn method(&self, t: &Ty, s: &str, d: usize) -> Option<Vec<usize>> {
        let r = self.method_(t, s, d); if d == 0 && r.as_ref().is_some_and(|v| v.is_empty()) && !COMMON.contains(&format!(" {s} ")) && let Some(v) = self.by_macro.get(s) { return if v.len() == 1 { Some(v.clone()) } else { None } } r
    }
    fn method_(&self, t: &Ty, s: &str, d: usize) -> Option<Vec<usize>> {
        if d > 5 { return None }
        let blanket = || self.ext_methods.get(&("*".to_string(), s.to_string())).cloned();
        match t {
            No => None,
            Adt(a, _) => {
                if let Some(v) = self.methods.get(&(*a, s.into())) { let v: Vec<usize> = v.iter().copied().filter(|i| self.items[*i].has_self).collect(); if !v.is_empty() { return Some(vec![v[0]]) } }
                if self.types[*a].kind == 2 && let Some(i) = self.trait_fn(*a, s, 0) { return Some(vec![i]) }
                for tr in self.impl_traits.get(a).into_iter().flatten() { if let Some(i) = self.trait_fn(*tr, s, 0) { return Some(vec![i]) } }
                if let Some(x) = self.assoc_ty(*a, "Deref::Target") && let Some(v) = self.method(&x, s, d + 1) && !v.is_empty() { return Some(v) }
                if let Some(x) = self.stand_in.get(a) && let Some(v) = self.method(&self.alias(*x), s, d + 1) && !v.is_empty() { return Some(v) }
                Some(blanket().unwrap_or_default())
            }
            Param(n, b) => { for x in b { if let Some(v) = self.method(x, s, d + 1) && !v.is_empty() { return Some(v) } } if let Some(v) = blanket() { return Some(v) } if n.starts_with('?') { None } else { Some(vec![]) } }
            Ext(n, _) => Some(self.ext_methods.get(&(n.clone(), s.into())).or_else(|| match n.as_str() { "str" => self.ext_methods.get(&("String".into(), s.into())), "Vec" => self.ext_methods.get(&("[]".into(), s.into())), _ => None }).cloned().or_else(|| self.ext_fn(n, s).filter(|i| self.items[*i].has_self).map(|i| vec![i])).or_else(blanket).unwrap_or_default()),
            Tup(_) => Some(self.ext_methods.get(&("()".into(), s.into())).cloned().unwrap_or_default()),
            Fun(_) => Some(blanket().unwrap_or_default()),
        }
    }
    /// What a `for` loop over it yields.
    fn item(&self, t: &Ty) -> Ty { if self.deep.get() > 24 { return No } self.deep.set(self.deep.get() + 1); let r = self.item_(t); self.deep.set(self.deep.get() - 1); r }
    fn item_(&self, t: &Ty) -> Ty {
        match t {
            Ext(n, a) => match n.as_str() { "Vec" | "HashSet" | "Iter" | "Option" => a.first().cloned().unwrap_or(No), "HashMap" => Tup(vec![a.first().cloned().unwrap_or(No), a.get(1).cloned().unwrap_or(No)]), "Range" => a.first().cloned().unwrap_or(No), _ => No },
            Adt(a, args) => { let x = self.assoc_ty(*a, "Iterator::Item").or_else(|| self.assoc_ty(*a, "IntoIterator::Item")).unwrap_or(No); if let (Some((_, i)), true) = (self.assoc.get(&(*a, "Item".into())), !args.is_empty()) { let mut m = HashMap::new(); Self::unify(&self.impls[*i].me, t, &mut m); return Self::subst(&x, &m) } if x == No && let Some(y) = self.assoc_ty(*a, "Deref::Target") { return self.item(&y) } x }
            Param(_, b) => b.iter().map(|x| self.item(x)).find(|x| *x != No).unwrap_or(No),
            _ => No,
        }
    }

    // ---------------------------------------------------------------- bodies
    fn body(&mut self, i: usize) {
        let it = &self.items[i]; let (n, cx) = (it.node, self.cx_of(i)); let Some(b) = fld(n, "body") else { return };
        let mut sc: Scope = vec![HashMap::new()];
        if let Some(p) = fld(n, "parameters") { for k in kids(p) { match k.kind() {
            "self_parameter" => { let me = self.me(&cx); sc[0].insert("self".into(), me); }
            "parameter" => { let t = fld(k, "type").map_or(No, |t| self.ty(t, &cx)); if let Some(p) = fld(k, "pattern") { if self.t(cx.file, p) == "self" { let me = if t == No { self.me(&cx) } else { t }; sc[0].insert("self".into(), me); } else { self.pat(p, &t, &cx, &mut sc); } } }
            _ => {} } } }
        self.ex(b, &cx, &mut sc);
    }
    /// Records a call, for every version of the function; only for its own version if the caller stands in the same `impl`.
    fn edge(&mut self, cx: &Cx, to: usize, n: Node, call: bool, guess: bool) {
        let mut all = vec![to]; all.extend(self.twins.get(&to).into_iter().flatten()); all.dedup();
        if let Owner::Impl(_) = cx.owner && let Some(own) = all.iter().copied().find(|i| self.items[*i].owner == cx.owner) { all = vec![own] }
        for to in all { let e = Edge { from: cx.func.map(|i| self.ids[i]), file: cx.file, to: self.ids[to], line: row(n), call, guess, off: false }; self.out.edges.push(e); }
    }
    fn look(&self, sc: &Scope, s: &str) -> Option<Ty> { sc.iter().rev().find_map(|m| m.get(s).cloned()) }
    fn pat(&mut self, p: Node<'a>, t: &Ty, cx: &Cx, sc: &mut Scope) {
        let f = cx.file;
        match p.kind() {
            "identifier" | "shorthand_field_identifier" => { let s = self.t(f, p); if s.starts_with(|c: char| c.is_uppercase()) { return } sc.last_mut().unwrap().insert(s.into(), t.clone()); }
            "mut_pattern" | "ref_pattern" | "reference_pattern" | "match_pattern" | "parenthesized_pattern" => { for k in kids(p) { if Some(k) == fld(p, "condition") { self.ex(k, cx, sc); } else if k.kind() != "mutable_specifier" { self.pat(k, t, cx, sc) } } }
            "tuple_pattern" => { let v = if let Tup(v) = t { v.clone() } else { vec![] }; let ks: Vec<_> = kids(p).into_iter().filter(|k| !k.kind().contains("comment")).collect(); let rest = ks.iter().position(|k| k.kind() == "remaining_field_pattern"); let c = ks.len();
                for (i, k) in ks.into_iter().enumerate() { let j = if rest.is_some_and(|r| i > r) { (v.len() + i).checked_sub(c) } else { Some(i) }; let x = j.and_then(|j| v.get(j)).cloned().unwrap_or(No); self.pat(k, &x, cx, sc) } }
            "or_pattern" => for k in kids(p) { self.pat(k, t, cx, sc) },
            "slice_pattern" => { let e = self.item(t); for k in kids(p) { self.pat(k, if k.kind() == "captured_pattern" { t } else { &e }, cx, sc) } }
            "captured_pattern" => { let ks = kids(p); if let Some(k) = ks.first() { self.pat(*k, t, cx, sc) } for k in ks.iter().skip(1) { self.pat(*k, t, cx, sc) } }
            "tuple_struct_pattern" => {
                let Some(ty) = fld(p, "type") else { return }; let path = self.segs(f, ty); let l = path.last().cloned().unwrap_or_default();
                let args: Vec<Node> = kids(p).into_iter().filter(|k| *k != ty).collect();
                let v: Vec<Ty> = match (l.as_str(), t) {
                    ("Some" | "Ok", Ext(_, a)) => vec![a.first().cloned().unwrap_or(No)], ("Err", Ext(_, a)) => vec![a.get(1).cloned().unwrap_or(No)], ("Some" | "Ok" | "Err", _) => vec![No],
                    _ => match self.path(cx, &path, false) { Res::Variant(a, v) => { let g = if let Adt(b, g) = t && *b == a { g.clone() } else { vec![] }; self.types[a].variants[&v].iter().map(|x| self.typed(a, x.1, &g)).collect() }
                        Res::Type(a) => { let g = if let Adt(b, g) = t && *b == a { g.clone() } else { vec![] }; (0..args.len()).map(|i| self.field(&Adt(a, g.clone()), &i.to_string())).collect() } _ => vec![] } };
                for (i, k) in args.into_iter().enumerate() { let x = v.get(i).cloned().unwrap_or(No); self.pat(k, &x, cx, sc) }
            }
            "struct_pattern" => {
                let Some(ty) = fld(p, "type") else { return }; let path = self.segs(f, ty);
                let (d, vs) = match self.path(cx, &path, false) { Res::Variant(a, v) => { let g = if let Adt(b, g) = t && *b == a { g.clone() } else { vec![] }; let fs = self.types[a].variants[&v].iter().map(|x| (x.0.clone(), self.typed(a, x.1, &g))).collect::<HashMap<_, _>>(); (No, Some(fs)) } Res::Type(a) => (if let Adt(b, _) = t && *b == a { t.clone() } else { Adt(a, vec![]) }, None), _ => (No, None) };
                for k in kids(p) { if k.kind() == "field_pattern" { if let Some(nm) = fld(k, "name") { let s = self.t(f, nm).to_string(); let x = match &vs { Some(m) => m.get(&s).cloned().unwrap_or(No), None => self.field(&d, &s) }; match fld(k, "pattern") { Some(q) => self.pat(q, &x, cx, sc), None => { sc.last_mut().unwrap().insert(s, x); } } } } }
            }
            _ => {}
        }
    }
    fn many(&mut self, n: Node<'a>, cx: &Cx, sc: &mut Scope) -> Ty { for k in kids(n) { self.ex(k, cx, sc); } No }
    fn opt(&mut self, n: Option<Node<'a>>, cx: &Cx, sc: &mut Scope) -> Ty { n.map_or(No, |n| self.ex(n, cx, sc)) }
    fn better(a: Ty, b: Ty) -> Ty { match (&a, &b) { (No, _) => b, (Ext(n, x), Ext(m, y)) if n == m && x.contains(&No) => Ext(n.clone(), (0..x.len().max(y.len())).map(|i| Self::better(x.get(i).cloned().unwrap_or(No), y.get(i).cloned().unwrap_or(No))).collect()), (Tup(v), _) if v.is_empty() => b, _ => a } }

    fn ex(&mut self, n: Node<'a>, cx: &Cx, sc: &mut Scope) -> Ty { let t = self.ex_(n, cx, sc); trim(t, 5) }
    fn ex_(&mut self, n: Node<'a>, cx: &Cx, sc: &mut Scope) -> Ty {
        let f = cx.file;
        if let Some(m) = self.src[f].macros.get(&n.start_byte()).cloned() && matches!(n.kind(), "tuple_expression" | "array_expression" | "block" | "parenthesized_expression" | "unit_expression") {
            let mut last = No; let mut first = No;
            if n.kind() == "block" { sc.push(HashMap::new()); }
            for (i, k) in kids(n).into_iter().enumerate() { last = self.ex(k, cx, sc); if i == 0 { first = last.clone(); } }
            if n.kind() == "block" { sc.pop(); }
            return match m.as_str() { "format" | "concat" | "stringify" | "include_str" | "env" => ext("str", vec![]), "vec" | "smallvec" => ext("Vec", vec![first]), "write" | "writeln" => ext("Result", vec![Tup(vec![]), No]), "dbg" => first, "matches" => ext("bool", vec![]), "panic" | "unreachable" | "todo" | "unimplemented" => No, "println" | "print" | "eprintln" | "eprint" | "assert" | "assert_eq" | "assert_ne" | "debug_assert" => Tup(vec![]), _ => { let _ = last; No } };
        }
        match n.kind() {
            "line_comment" | "block_comment" | "attribute_item" | "inner_attribute_item" | "function_item" | "impl_item" | "struct_item" | "enum_item" | "trait_item" | "use_declaration" | "macro_definition" | "type_item" | "lifetime" | "label" | "mod_item" => No,
            "string_literal" | "raw_string_literal" => ext("str", vec![]), "char_literal" => ext("char", vec![]), "boolean_literal" => ext("bool", vec![]), "integer_literal" => ext("int", vec![]), "float_literal" => ext("f64", vec![]),
            "self" => self.look(sc, "self").unwrap_or(No),
            "identifier" => { let s = self.t(f, n); if let Some(t) = self.look(sc, s) { return t } self.value(&[s.trim_start_matches("r#").to_string()], n, cx) }
            "scoped_identifier" => { if let Some(p) = fld(n, "path") && matches!(p.kind(), "bracketed_type" | "generic_type") { let nm = fld(n, "name").map(|x| self.t(f, x).to_string()).unwrap_or_default(); if let Some(i) = self.on_type(p, &nm, cx) { self.edge(cx, i, n, false, false); let r = self.ret(i, None, &[], None); return Fun(Box::new(r)) } return No } let p = self.segs(f, n); self.value(&p, n, cx) }
            "generic_function" => fld(n, "function").map_or(No, |x| self.ex(x, cx, sc)),
            "block" | "unsafe_block" | "async_block" | "const_block" | "try_block" => {
                sc.push(HashMap::new()); let ks = kids(n); let mut last = Tup(vec![]);
                for k in ks { let r = self.ex(k, cx, sc); last = if matches!(k.kind(), "expression_statement") { if self.t(f, k).ends_with(';') { Tup(vec![]) } else { r } } else if matches!(k.kind(), "let_declaration" | "line_comment" | "block_comment" | "label") { last } else { r }; }
                sc.pop(); last
            }
            "expression_statement" => kids(n).first().map_or(No, |k| self.ex(*k, cx, sc)),
            "let_declaration" => {
                let v = self.opt(fld(n, "value"), cx, sc); let t = fld(n, "type").map(|t| self.ty(t, cx)); if let Some(a) = fld(n, "alternative") { self.ex(a, cx, sc); }
                let t = match t { Some(t) if t != No => Self::better(t, v), _ => v }; if let Some(p) = fld(n, "pattern") { self.pat(p, &t, cx, sc); } Tup(vec![])
            }
            "let_condition" => { let v = self.opt(fld(n, "value"), cx, sc); if let Some(p) = fld(n, "pattern") { self.pat(p, &v, cx, sc); } ext("bool", vec![]) }
            "let_chain" => { self.many(n, cx, sc); ext("bool", vec![]) }
            "if_expression" => { sc.push(HashMap::new()); self.opt(fld(n, "condition"), cx, sc); let a = self.opt(fld(n, "consequence"), cx, sc); sc.pop(); let b = fld(n, "alternative").map(|x| { let k = kids(x); k.first().map_or(No, |k| self.ex(*k, cx, sc)) }); match b { Some(b) => Self::better(a, b), None => a } }
            "while_expression" => { sc.push(HashMap::new()); self.opt(fld(n, "condition"), cx, sc); self.opt(fld(n, "body"), cx, sc); sc.pop(); Tup(vec![]) }
            "loop_expression" => { self.opt(fld(n, "body"), cx, sc); No }
            "for_expression" => { let v = self.opt(fld(n, "value"), cx, sc); let it = self.item(&v); sc.push(HashMap::new()); if let Some(p) = fld(n, "pattern") { self.pat(p, &it, cx, sc); } self.opt(fld(n, "body"), cx, sc); sc.pop(); Tup(vec![]) }
            "match_expression" => {
                let v = self.opt(fld(n, "value"), cx, sc); let mut r = No;
                for a in fld(n, "body").map(kids).unwrap_or_default() { if a.kind() == "match_arm" { sc.push(HashMap::new()); if let Some(p) = fld(a, "pattern") { self.pat(p, &v, cx, sc); } let x = self.opt(fld(a, "value"), cx, sc); sc.pop(); r = Self::better(r, x); } } r
            }
            "try_expression" | "await_expression" => { let t = kids(n).first().map_or(No, |k| self.ex(*k, cx, sc)); if n.kind() == "await_expression" {
                // an async lock gives the guard itself, not a Result
                let lock = kids(n).first().and_then(|c| fld(*c, "function")).and_then(|g| fld(g, "field")).is_some_and(|m| matches!(self.t(cx.file, m), "lock" | "read" | "write"));
                return match t { Ext(n, a) if lock && n == "Result" => a.into_iter().next().unwrap_or(No), t => t } } match t { Ext(n, a) if matches!(n.as_str(), "Option" | "Result" | "Poll") => a.into_iter().next().unwrap_or(No), _ => No } }
            "reference_expression" => self.opt(fld(n, "value"), cx, sc),
            "unary_expression" => { let k = kids(n).first().copied(); let t = self.opt(k, cx, sc); if self.t(f, n).starts_with('*') && let Adt(a, _) = &t && let Some(x) = self.assoc_ty(*a, "Deref::Target") { return x } t }
            "parenthesized_expression" => { let mut t = No; for k in kids(n) { t = self.ex(k, cx, sc) } t }
            "tuple_expression" => Tup(kids(n).into_iter().map(|k| self.ex(k, cx, sc)).collect()), "unit_expression" => Tup(vec![]),
            "array_expression" => { let v: Vec<Ty> = kids(n).into_iter().map(|k| self.ex(k, cx, sc)).collect(); ext("Vec", vec![v.into_iter().fold(No, Self::better)]) }
            "binary_expression" => { let a = self.opt(fld(n, "left"), cx, sc); let b = self.opt(fld(n, "right"), cx, sc); let op = fld(n, "operator").map_or("", |o| self.t(f, o)); match op { "==" | "!=" | "<" | ">" | "<=" | ">=" | "&&" | "||" => ext("bool", vec![]), _ => match &a { Adt(x, _) => self.assoc_ty(*x, "Output").unwrap_or(a), No => if matches!(b, Ext(..)) { b } else { No }, _ => a } } }
            "range_expression" => { let v: Vec<Ty> = kids(n).into_iter().map(|k| self.ex(k, cx, sc)).collect(); ext("Range", vec![v.into_iter().fold(No, Self::better)]) }
            "type_cast_expression" => { self.opt(fld(n, "value"), cx, sc); fld(n, "type").map_or(No, |t| self.ty(t, cx)) }
            "index_expression" => { let k = kids(n); let a = k.first().map_or(No, |x| self.ex(*x, cx, sc)); let i = k.get(1).map_or(No, |x| self.ex(*x, cx, sc)); let range = matches!(&i, Ext(n, _) if n == "Range"); match a { Ext(ref m, _) if range || m == "str" => a, Ext(m, v) if m == "Vec" => v.into_iter().next().unwrap_or(No), Ext(m, v) if m == "HashMap" => v.into_iter().nth(1).unwrap_or(No), Adt(x, _) => self.assoc_ty(x, "Index::Output").unwrap_or(No), _ => No } }
            "field_expression" => { let t = self.opt(fld(n, "value"), cx, sc); fld(n, "field").map_or(No, |x| self.field(&t, self.t(f, x))) }
            "struct_expression" => { if let Some(b) = fld(n, "body") { for k in kids(b) { match k.kind() { "field_initializer" => { self.opt(fld(k, "value"), cx, sc); } "base_field_initializer" => { self.many(k, cx, sc); } _ => {} } } } let Some(t) = fld(n, "name") else { return No }; let p = self.segs(f, t); match self.path(cx, &p, false) { Res::Variant(a, _) => Adt(a, vec![]), _ => self.ty(t, cx) } }
            "closure_expression" => { let r = self.closure(n, &[], cx, sc); Fun(Box::new(r)) }
            "assignment_expression" => { let v = self.opt(fld(n, "right"), cx, sc); if let Some(l) = fld(n, "left") { let t = self.ex(l, cx, sc); if t == No && l.kind() == "identifier" { let s = self.t(f, l).to_string(); if let Some(m) = sc.iter_mut().rev().find(|m| m.contains_key(&s)) { m.insert(s, v); } } } Tup(vec![]) }
            "call_expression" => self.call(n, cx, sc),
            "return_expression" | "break_expression" => { self.many(n, cx, sc); No }
            _ => self.many(n, cx, sc),
        }
    }
    fn closure(&mut self, n: Node<'a>, given: &[Ty], cx: &Cx, sc: &mut Scope) -> Ty {
        sc.push(HashMap::new());
        if let Some(p) = fld(n, "parameters") { for (i, k) in kids(p).into_iter().enumerate() { if k.kind() == "parameter" { let t = fld(k, "type").map_or(No, |t| self.ty(t, cx)); if let Some(q) = fld(k, "pattern") { self.pat(q, &t, cx, sc); } } else { let t = given.get(i).cloned().unwrap_or(No); self.pat(k, &t, cx, sc); } } }
        let r = self.opt(fld(n, "body"), cx, sc); sc.pop();
        fld(n, "return_type").map(|t| self.ty(t, cx)).filter(|t| *t != No).unwrap_or(r)
    }
    /// A name used as a value: constant, unit variant, or a function passed on.
    fn value(&mut self, p: &[String], n: Node<'a>, cx: &Cx) -> Ty {
        match self.path(cx, p, false) {
            Res::Fn(i) => { self.edge(cx, i, n, false, false); let r = self.ret(i, None, &[], None); return Fun(Box::new(r)) }
            Res::Variant(a, v) => { let t = Adt(a, vec![]); return if self.types[a].variants[&v].is_empty() { t } else { Fun(Box::new(t)) } }
            Res::Type(a) if self.types[a].kind == 0 => return Adt(a, vec![]), _ => {}
        }
        if let Some((m, l)) = self.const_home(p, cx) && let Some((c, file)) = self.mods.get(&m).and_then(|x| x.consts.get(&l)).copied() && let Some(t) = fld(c, "type") { return self.ty(t, &Cx { file, module: m, owner: Owner::Free, func: None }) }
        No
    }
    fn const_home(&self, p: &[String], cx: &Cx) -> Option<(String, String)> {
        let l = p.last()?.clone();
        let find = |m: &str| self.mods.get(m).is_some_and(|x| x.consts.contains_key(&l));
        if p.len() == 1 {
            if find(&cx.module) { return Some((cx.module.clone(), l)) }
            let md = self.mods.get(&cx.module)?;
            if let Some(u) = md.uses.get(&l) && u.len() > 1 && let Res::Mod(m) = self.path(cx, &u[..u.len() - 1], true) { return Some((m, u.last()?.clone())) }
            for g in &md.globs { if let Res::Mod(m) = self.path(cx, g, true) && find(&m) { return Some((m, l)) } }
            return None
        }
        if let Res::Mod(m) = self.path(cx, &p[..p.len() - 1], true) { return Some((m, l)) } None
    }
    /// `<T as Trait>::name` or `Type::<X>::name`
    fn on_type(&self, p: Node<'a>, nm: &str, cx: &Cx) -> Option<usize> {
        let k = if p.kind() == "bracketed_type" { *kids(p).first()? } else { p };
        if k.kind() == "qualified_type" {
            let t = fld(k, "type").map_or(No, |t| self.ty(t, cx)); if let Adt(a, _) = t && let Some(v) = self.methods.get(&(a, nm.into())) { return Some(v[0]) }
            let tr = self.segs(cx.file, fld(k, "alias")?); return match self.path(cx, &tr, true) { Res::Type(x) => self.trait_fn(x, nm, 0), _ => None }
        }
        self.fn_of(&self.ty(k, cx), nm)
    }
    fn fn_of(&self, t: &Ty, nm: &str) -> Option<usize> { match t { Adt(a, _) => if let Res::Fn(i) = self.assoc_fn(*a, nm) { Some(i) } else { None }, Param(_, b) => b.iter().find_map(|x| self.fn_of(x, nm)), Ext(n, _) => self.ext_fn(n, nm), _ => None } }

    fn call(&mut self, n: Node<'a>, cx: &Cx, sc: &mut Scope) -> Ty {
        let f = cx.file; let Some(mut g) = fld(n, "function") else { return self.many(n, cx, sc) }; let an: Vec<Node> = fld(n, "arguments").map(kids).unwrap_or_default().into_iter().filter(|k| !k.kind().contains("comment") && k.kind() != "attribute_item").collect();
        let turbo = if g.kind() == "generic_function" { let t = fld(g, "type_arguments").and_then(|a| kids(a).into_iter().find(|k| k.kind() != "lifetime")).map(|t| self.ty(t, cx)); g = fld(g, "function").unwrap_or(g); t } else { None };
        if g.kind() == "field_expression" { return self.mcall(n, g, &an, turbo, cx, sc) }
        if g.kind() == "identifier" && let Some(t) = self.look(sc, self.t(f, g)) { let _: Vec<Ty> = an.iter().map(|a| self.ex(*a, cx, sc)).collect(); return match t { Fun(r) => *r, Param(_, b) => b.into_iter().find_map(|x| if let Fun(r) = x { Some(*r) } else { None }).unwrap_or(No), _ => No } }
        if matches!(g.kind(), "identifier" | "scoped_identifier") {
            let p = self.segs(f, g); let nm = p.last().cloned().unwrap_or_default();
            if self.by_name.contains_key(&nm) { self.out.seen.insert((f, row(g), nm.clone())); if g.start_position().row != g.end_position().row { self.out.seen.insert((f, g.end_position().row + 1, nm.clone())); } }
            let mut recv = None;
            let r = if g.kind() == "scoped_identifier" && let Some(q) = fld(g, "path") && matches!(q.kind(), "bracketed_type" | "generic_type") { let k = if q.kind() == "bracketed_type" { kids(q).first().copied() } else { Some(q) }; if let Some(k) = k && k.kind() != "qualified_type" { recv = Some(self.ty(k, cx)); } self.on_type(q, &nm, cx).map_or(Res::None, Res::Fn) }
                else if p.len() == 2 && let Some(t) = self.generic(cx, &p[0]) { recv = Some(t.clone()); self.fn_of(&t, &nm).map_or(Res::Ext(nm.clone()), Res::Fn) }
                else { if p.len() == 2 && p[0] == "Self" { recv = Some(self.me(cx)); } self.path(cx, &p, false) };
            let r = if let (Res::None | Res::Ext(_), 2) = (&r, p.len()) && let Some(k) = fld(g, "path") && matches!(k.kind(), "identifier" | "self") { let t = if p[0] == "Self" { self.me(cx) } else { No }; self.fn_of(&t, &nm).map_or(r, Res::Fn) } else { r };
            // arguments: closures get the parameter types of the function they are passed to
            let want: Vec<Ty> = if let Res::Fn(i) = r { self.closure_params(i) } else { vec![] };
            let args: Vec<Ty> = an.iter().enumerate().map(|(i, a)| if a.kind() == "closure_expression" && let Some(Tup(v)) = want.get(i) { let v = v.clone(); Fun(Box::new(self.closure(*a, &v, cx, sc))) } else { self.ex(*a, cx, sc) }).collect();
            return match r {
                Res::Fn(i) => {
                    let mut to = i;
                    if let Owner::Trait(t) = self.items[i].owner && !args.is_empty() && self.items[i].has_self && let Some(v) = self.method(&args[0], &nm, 0) && let Some(j) = v.first() && matches!(self.items[*j].owner, Owner::Impl(k) if self.impls[k].of == Some(t)) { to = *j; }
                    self.edge(cx, to, g, true, false); let off = self.items[i].has_self as usize; let me = if off == 1 { args.first().cloned() } else { recv };
                    self.ret(to, me.as_ref(), args.get(off..).unwrap_or(&[]), turbo)
                }
                Res::Variant(a, _) => Adt(a, vec![]),
                Res::Type(a) => { let d = &self.types[a]; let mut m = HashMap::new(); let c = Cx { file: d.file, module: d.module.clone(), owner: Owner::Free, func: None }; for (i, x) in args.iter().enumerate() { if let Some(ft) = d.fields.get(&i.to_string()) && let Some(p) = d.params.iter().position(|p| self.t(c.file, *ft).trim_start_matches('&') == p) { m.insert(p, x.clone()); } } Adt(a, (0..d.params.len()).map(|i| m.get(&i).cloned().unwrap_or(No)).collect()) }
                Res::Ext(_) | Res::None | Res::Mod(_) => {
                    // Default::default(), or a name that leads nowhere although the project has such a function
                    let inferred = (p.len() == 2 && p[0] == "Default" && nm == "default") || (p.len() > 2 && (p[0] == "Self" || self.generic(cx, &p[0]).is_some()));
                    if self.by_name.contains_key(&nm) && (inferred || r == Res::None) && self.by_name[&nm].iter().any(|i| inferred || self.arity(*i) + self.items[*i].has_self as usize == an.len()) { self.out.open.push(Open { from: cx.func.map(|i| self.ids[i]), file: f, name: nm.clone(), line: g.end_position().row + 1 }); }
                    // ser::Error::custom(..): a trait of another package that one of our types implements
                    else if p.len() > 1 { let q = &p[p.len() - 2]; let c: Vec<usize> = self.by_name.get(&nm).into_iter().flatten().copied().filter(|i| matches!(self.items[*i].owner, Owner::Impl(k) if self.impls[k].tr.is_some() && self.impls[k].of.is_none() && self.impls[k].of_name == *q)).collect();
                        if !c.is_empty() { match args.first().filter(|_| self.items[c[0]].has_self).and_then(|t| self.method(t, &nm, 0)) {
                            Some(v) => if let Some(i) = v.first() { self.edge(cx, *i, g, true, false); return self.ret(*i, args.first(), args.get(1..).unwrap_or(&[]), turbo) },
                            None => self.out.open.push(Open { from: cx.func.map(|i| self.ids[i]), file: f, name: nm.clone(), line: g.end_position().row + 1 }) } } }
                    if nm == "default" && p.len() >= 2 && let Res::Type(a) = self.path(cx, &p[..p.len() - 1], true) { return Adt(a, vec![]) }
                    self.std_fn(&p, args, turbo, n, cx) }
            };
        }
        let t = self.ex(g, cx, sc); for a in &an { self.ex(*a, cx, sc); } if let Fun(r) = t { *r } else { No }
    }
    /// For each parameter of function `i`: the argument types of the closure it takes, as a tuple.
    fn closure_params(&self, i: usize) -> Vec<Ty> {
        let it = &self.items[i]; let cx = self.cx_of(i); let mut v = vec![];
        for p in fld(it.node, "parameters").map(kids).unwrap_or_default() { if p.kind() != "parameter" { continue }
            let t = fld(p, "type"); let mut x = No;
            if let Some(t) = t { let mut b = vec![t]; let s = self.t(it.file, t); if t.kind() == "type_identifier" { for w in kids(it.node).into_iter().filter(|k| k.kind() == "where_clause") { for q in kids(w) { if fld(q, "left").is_some_and(|l| self.t(it.file, l) == s) && let Some(z) = fld(q, "bounds") { b.push(z) } } } if let Some(tp) = fld(it.node, "type_parameters") { for q in kids(tp) { if fld(q, "name").or(fld(q, "left")).is_some_and(|l| self.t(it.file, l) == s) && let Some(z) = fld(q, "bounds") { b.push(z) } } } }
                while let Some(n) = b.pop() { if n.kind() == "function_type" { if let Some(a) = fld(n, "parameters") { x = Tup(kids(a).into_iter().map(|k| self.ty(k, &cx)).collect()); } break } b.extend(kids(n)); } }
            v.push(x) }
        v
    }
    fn std_fn(&mut self, p: &[String], mut a: Vec<Ty>, turbo: Option<Ty>, n: Node<'a>, cx: &Cx) -> Ty {
        let l = p.last().map_or("", |x| x.as_str()); let ty = if p.len() > 1 { p[p.len() - 2].as_str() } else { "" }; let first = || a.first().cloned().unwrap_or(No); let _ = (n, cx);
        match (ty, l) {
            ("", "Some") => ext("Option", vec![a.pop().unwrap_or(No)]), ("", "Ok") => ext("Result", vec![a.pop().unwrap_or(No), No]), ("", "Err") => ext("Result", vec![No, a.pop().unwrap_or(No)]),
            ("Box" | "Rc" | "Arc" | "RefCell" | "Cell" | "Mutex" | "RwLock" | "Pin" | "Reverse" | "Wrapping" | "ManuallyDrop", _) => first(), ("mem", "take" | "replace") => first(), ("iter", "once") => ext("Iter", vec![first()]), ("cmp", _) => first(),
            ("Vec" | "VecDeque" | "BinaryHeap", _) => ext("Vec", vec![No]), ("String", _) | ("fs", "read_to_string") | ("char", _) => if l == "from_utf8" { ext("Result", vec![ext("str", vec![])]) } else if l == "read_to_string" { ext("Result", vec![ext("str", vec![])]) } else { ext("str", vec![]) },
            ("str", "from_utf8") => ext("Result", vec![ext("str", vec![])]), ("fs", "read") => ext("Result", vec![ext("Vec", vec![ext("u8", vec![])])]), ("Path" | "PathBuf", _) => ext("Path", vec![]), ("HashMap" | "BTreeMap", _) => ext("HashMap", vec![No, No]), ("HashSet" | "BTreeSet", _) => ext("HashSet", vec![No]),
            ("File", "open" | "create") => ext("Result", vec![ext("File", vec![])]), ("Cursor" | "BufReader" | "BufWriter", _) => ext(ty, a), ("Command", _) => ext("Command", vec![]), ("Default", _) | ("", "default") => turbo.unwrap_or(No),
            (t, "new" | "from" | "default" | "with_capacity") if t.starts_with(|c: char| c.is_uppercase()) => ext(t, vec![]), _ => No,
        }
    }

    fn mcall(&mut self, n: Node<'a>, g: Node<'a>, an: &[Node<'a>], turbo: Option<Ty>, cx: &Cx, sc: &mut Scope) -> Ty {
        let f = cx.file; let (Some(v), Some(m)) = (fld(g, "value"), fld(g, "field")) else { return self.many(n, cx, sc) };
        let t = self.ex(v, cx, sc); let nm = self.t(f, m).to_string(); if self.by_name.contains_key(&nm) { self.out.seen.insert((f, row(m), nm.clone())); }
        let found = self.method(&t, &nm, 0); let known = found.as_ref().is_some_and(|x| !x.is_empty());
        let want: Vec<Ty> = if known { self.closure_params(found.as_ref().unwrap()[0]) } else { vec![] };
        let given = self.std_closure(&t, &nm); let mut acc = No;
        let args: Vec<Ty> = an.iter().enumerate().map(|(i, a)| {
            if a.kind() == "closure_expression" { let p = if let Some(Tup(v)) = want.get(i) { v.clone() } else if nm.contains("fold") { vec![acc.clone(), given.first().cloned().unwrap_or(No)] } else { given.clone() }; Fun(Box::new(self.closure(*a, &p, cx, sc))) }
            else { let x = self.ex(*a, cx, sc); if i == 0 { acc = x.clone(); } x } }).collect();
        match found {
            Some(v) if !v.is_empty() => { self.edge(cx, v[0], m, true, false); return self.ret(v[0], Some(&t), &args, turbo) }
            Some(_) => {}
            None => {
                let c: Vec<usize> = self.by_name.get(&nm).into_iter().flatten().copied().filter(|i| self.items[*i].has_self && self.arity(*i) == an.len()).collect();
                if !c.is_empty() {
                    let owners: HashSet<String> = c.iter().map(|i| self.funcs[self.ids[*i]].qual.clone()).collect();
                    if owners.len() == 1 && !COMMON.contains(&format!(" {nm} ")) { self.edge(cx, c[0], m, true, true); return self.ret(c[0], None, &args, turbo) }
                    self.out.open.push(Open { from: cx.func.map(|i| self.ids[i]), file: f, name: nm.clone(), line: row(m) });
                }
            }
        }
        if let Fun(r) = self.field(&t, &nm) { return *r }
        self.std_method(&t, &nm, &args, turbo)
    }
    fn arity(&self, i: usize) -> usize { fld(self.items[i].node, "parameters").map_or(0, |p| kids(p).iter().filter(|k| k.kind() == "parameter").count()) }
    fn std_closure(&self, t: &Ty, m: &str) -> Vec<Ty> {
        let i = self.item(t);
        match m { "map_err" | "unwrap_or_else" | "or_else" => vec![if let Ext(_, a) = t { a.get(1).cloned().unwrap_or(No) } else { No }], "sort_by" | "max_by" | "min_by" | "sort_unstable_by" | "windows" | "dedup_by" | "is_sorted_by" | "reduce" => vec![i.clone(), i],
            "map" | "and_then" | "is_some_and" | "is_ok_and" | "is_none_or" | "map_or" | "map_or_else" | "inspect" if matches!(t, Ext(n, _) if n == "Result") => vec![if let Ext(_, a) = t { a.first().cloned().unwrap_or(No) } else { No }],
            "chars" => vec![], "retain" if matches!(t, Ext(n, _) if n == "HashMap") => if let Tup(v) = i { v } else { vec![] }, "split" | "trim_matches" | "trim_start_matches" | "trim_end_matches" | "find" if matches!(t, Ext(n, _) if n == "str") => vec![ext("char", vec![])], _ => vec![i] }
    }
    fn std_method(&self, t: &Ty, m: &str, a: &[Ty], turbo: Option<Ty>) -> Ty {
        let one = |t: &Ty| if let Ext(_, a) = t { a.first().cloned().unwrap_or(No) } else { No }; let s = || ext("str", vec![]); let o = |x: Ty| ext("Option", vec![x]); let it = |x: Ty| ext("Iter", vec![x]);
        let fret = || a.iter().rev().find_map(|x| if let Fun(r) = x { Some((**r).clone()) } else { None }).unwrap_or(No);
        let name = if let Ext(n, _) = t { n.as_str() } else { "" };
        match m {
            "lock" | "try_lock" | "read" | "write" | "into_inner" | "get_mut" if matches!(name, "Mutex" | "RwLock") => ext("Result", vec![if let Ext(_, a) = t { a.last().cloned().unwrap_or(No) } else { No }]),
            "borrow" | "borrow_mut" | "get_mut" | "into_inner" | "get" | "take" | "replace" if matches!(name, "RefCell" | "Cell") => one(t),
            "clone" | "to_owned" | "borrow" | "borrow_mut" | "as_ref" | "as_mut" | "as_deref" | "as_deref_mut" | "cloned" | "copied" | "by_ref" | "rev" | "skip" | "step_by" | "filter" | "skip_while" | "take_while" | "peekable" | "inspect" | "or" | "or_else" | "to_vec" | "as_slice" | "as_mut_slice" | "into_boxed_slice" | "chain" | "cycle" | "fuse" | "iter_mut_ref" | "as_mut_ref" | "map_err" | "max" | "min" | "abs" | "saturating_sub" | "saturating_add" | "wrapping_add" | "wrapping_sub" | "pow" | "clamp" | "get_ref" | "into_inner" | "lock_ref" => if name == "" && matches!(t, Param(..)) && m == "as_ref" { No } else if matches!(m, "max" | "min") && name == "Iter" { o(one(t)) } else { t.clone() },
            "take" => t.clone(), "lock" | "read" | "write" if name != "File" => ext("Result", vec![t.clone()]),
            "iter" | "iter_mut" | "into_iter" | "drain" => it(self.item(t)),
            "unwrap" | "expect" | "unwrap_or" | "unwrap_or_default" | "unwrap_or_else" | "unwrap_unchecked" | "get_or_insert_with" | "get_or_insert" | "insert" if matches!(name, "Option" | "Result") => { let x = one(t); if x != No { x } else { a.first().map_or(No, |y| if let Fun(r) = y { (**r).clone() } else { y.clone() }) } }
            "unwrap_err" | "expect_err" => if let Ext(_, a) = t { a.get(1).cloned().unwrap_or(No) } else { No }, "ok" => o(one(t)), "err" => o(if let Ext(_, a) = t { a.get(1).cloned().unwrap_or(No) } else { No }), "ok_or" | "ok_or_else" => ext("Result", vec![one(t), a.first().map_or(No, |y| if let Fun(r) = y { (**r).clone() } else { y.clone() })]),
            "and_then" | "then" if m == "and_then" => fret(), "then" => o(fret()), "then_some" => o(a.first().cloned().unwrap_or(No)), "map_or" | "map_or_else" => { let x = a.first().map_or(No, |y| if let Fun(r) = y { (**r).clone() } else { y.clone() }); if x == No { fret() } else { x } }
            "map" | "map_while" | "scan" => match name { "Option" => o(fret()), "Result" => ext("Result", vec![fret(), if let Ext(_, a) = t { a.get(1).cloned().unwrap_or(No) } else { No }]), _ => { let r = fret(); it(if m == "map" { r } else { one(&r) }) } },
            "filter_map" => it(one(&fret())), "flat_map" => { let r = fret(); it(self.item(&r)) } "flatten" => { let x = self.item(t); let y = self.item(&x); if name == "Option" { x } else { it(if y == No { one(&x) } else { y }) } }
            "next" | "last" | "first" | "peek" | "pop" | "find" | "max_by_key" | "min_by_key" | "max_by" | "min_by" | "first_mut" | "last_mut" | "pop_front" | "pop_back" | "next_back" | "nth" | "front" | "back" | "next_if" | "reduce" if name != "str" => o(self.item(t)),
            "find_map" => fret(), "fold" | "try_fold" => a.first().cloned().unwrap_or(No),
            "get" | "get_mut" | "remove" => match t { Ext(n, v) if n == "HashMap" => o(v.get(1).cloned().unwrap_or(No)), Ext(n, v) if n == "Vec" => { let r = a.first().is_some_and(|x| matches!(x, Ext(n, _) if n == "Range")); if m == "remove" { one(t) } else if r { o(ext("Vec", v.clone())) } else { o(one(t)) } } Ext(n, _) if n == "str" => o(s()), _ => No },
            "values" | "values_mut" | "into_values" => it(if let Ext(_, a) = t { a.get(1).cloned().unwrap_or(No) } else { No }), "keys" => it(one(t)), "or_insert" | "or_insert_with" | "or_default" => one(t), "entry" => ext("Entry", vec![if let Ext(_, a) = t { a.get(1).cloned().unwrap_or(No) } else { No }]),
            "enumerate" => it(Tup(vec![ext("usize", vec![]), self.item(t)])), "zip" => it(Tup(vec![self.item(t), a.first().map_or(No, |x| self.item(x))])), "partition" | "unzip" => No,
            "chunks" | "windows" | "chunks_exact" | "split_at_items" => it(t.clone()), "split_at" | "split_at_mut" => Tup(vec![t.clone(), t.clone()]), "split_first" | "split_last" => o(Tup(vec![one(t), t.clone()])),
            "collect" | "sum" | "product" | "parse" | "try_into" | "into" => match (m, turbo) { ("parse", x) => ext("Result", vec![x.unwrap_or(No)]), (_, Some(Ext(n, mut v))) => { if n == "Vec" && v.first().is_none_or(|x| *x == No) { v = vec![self.item(t)]; } Ext(n, v) } (_, Some(x)) => x, ("collect", None) => No, ("sum", None) => self.item(t), _ => No },
            "to_string" | "trim" | "trim_start" | "trim_end" | "to_lowercase" | "to_uppercase" | "to_ascii_lowercase" | "replace" | "join" | "concat" | "as_str" | "repeat" | "to_string_lossy" | "trim_end_matches" | "trim_start_matches" | "trim_matches" | "display" if name != "Path" || m != "join" => s(),
            "join" | "parent" | "with_extension" | "to_path_buf" | "path" | "canonicalize" => if m == "parent" { o(ext("Path", vec![])) } else { ext("Path", vec![]) },
            "strip_prefix" | "strip_suffix" | "to_str" | "file_name" | "extension" | "file_stem" => o(s()), "split_once" | "rsplit_once" => o(Tup(vec![s(), s()])), "chars" => it(ext("char", vec![])), "bytes" => it(ext("u8", vec![])), "char_indices" => it(Tup(vec![ext("usize", vec![]), ext("char", vec![])])),
            "lines" | "split" | "split_whitespace" | "splitn" | "rsplit" | "split_terminator" => it(if name == "str" { s() } else { t.clone() }), "as_bytes" | "into_bytes" | "to_le_bytes" | "to_be_bytes" => ext("Vec", vec![ext("u8", vec![])]),
            "len" | "count" | "capacity" => ext("usize", vec![]), "position" => o(ext("usize", vec![])), "is_empty" | "contains" | "is_some" | "is_none" | "is_ok" | "is_err" | "starts_with" | "ends_with" | "any" | "all" | "contains_key" | "eq" | "exists" => ext("bool", vec![]), _ => No,
        }
    }
}

/// Cut types that are nested deeper than anyone can use.
fn trim(t: Ty, d: usize) -> Ty {
    let all = |v: Vec<Ty>| v.into_iter().take(12).map(|x| trim(x, d - 1)).collect::<Vec<_>>();
    match t { No => No, Ext(n, a) if a.is_empty() || d == 0 => Ext(n, vec![]), Adt(i, a) if a.is_empty() || d == 0 => Adt(i, vec![]), _ if d == 0 => No, Adt(i, a) => Adt(i, all(a)), Ext(n, a) => Ext(n, all(a)), Param(n, a) => Param(n, all(a)), Tup(a) => Tup(all(a)), Fun(r) => Fun(Box::new(trim(*r, d - 1))) }
}
fn sub(m: &str, s: &str) -> String { if m.ends_with('|') { format!("{m}{s}") } else { format!("{m}::{s}") } }
fn up(m: &str) -> String { let (k, p) = m.split_once('|').unwrap_or((m, "")); format!("{k}|{}", p.rsplit_once("::").map_or("", |x| x.0)) }
/// "a/src/b/c.rs" -> "a|b::c"
fn module_of(path: &str) -> String {
    let p = path.trim_end_matches(".rs"); let s: Vec<&str> = p.split('/').collect();
    let Some(i) = s.iter().rposition(|x| *x == "src") else { return format!("{p}|") };
    let k = s[..i].join("/"); let mut r = &s[i + 1..];
    if r.first() == Some(&"bin") && r.len() > 1 { return format!("{k}/bin/{}|{}", r[1], r[2..].join("::")) }
    if r.last() == Some(&"mod") || (r.len() == 1 && matches!(r[0], "lib" | "main")) { r = &r[..r.len() - 1]; }
    format!("{k}|{}", r.join("::"))
}
/// The comment lines directly above an item.
fn doc_above(text: &str, at: usize) -> String {
    let mut v = vec![];
    for l in text[..at].trim_end_matches([' ', '\t']).trim_end_matches('\n').rsplit('\n') { let l = l.trim(); if let Some(d) = l.strip_prefix("///").or_else(|| l.strip_prefix("//")) { v.push(d.trim().to_string()) } else if l.starts_with("#[") { continue } else { break } }
    v.reverse(); v.join("\n")
}
