//! Python: collect modules, classes and functions, then decide every call by asking "what is this expression?" on demand.
use crate::graph::{self, Edge, Graph, Lang, Open, Source, fld, kids, row, squeeze};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use tree_sitter::Node;

#[derive(Clone, PartialEq, Debug)]
enum A { Mod(usize), Class(usize), Inst(usize), Func(usize), Bound(usize), Ext(String, Vec<T>), Tup(Vec<T>) }
/// Every type an expression may have; empty = unknown.
type T = Vec<A>;
use A::*;

#[derive(Clone)]
enum Bind<'a> { Fn(usize), Class(usize), Import(String, Option<String>), Value(Node<'a>), Typed(Node<'a>, Option<Node<'a>>), Each(Node<'a>, Vec<usize>), With(Node<'a>), Part(Node<'a>, Vec<usize>), Caught(Node<'a>), Unknown }
#[derive(Default)]
struct Scope<'a> { names: HashMap<String, Vec<Bind<'a>>>, stars: Vec<String> }
struct Def<'a> { node: Node<'a>, module: usize, class: Option<usize>, parent: Option<usize>, scope: Scope<'a>, deco: Vec<String>, first: Option<String> }
struct Class<'a> { name: String, module: usize, func: Option<usize>, bases: Vec<Node<'a>>, scope: Scope<'a>, attrs: HashMap<String, Vec<(Bind<'a>, usize)>> }
struct Module<'a> { file: usize, name: String, package: bool, scope: Scope<'a> }
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct At { module: usize, func: Option<usize>, class: Option<usize> }

pub struct Python<'a> {
    src: &'a [Source], mods: Vec<Module<'a>>, by_mod: HashMap<String, usize>, defs: Vec<Def<'a>>, classes: Vec<Class<'a>>, base: usize, by_name: HashMap<String, Vec<usize>>,
    memo: RefCell<HashMap<(usize, usize), T>>, busy: RefCell<HashSet<(usize, usize)>>, depth: RefCell<usize>, cut: RefCell<usize>, temp: RefCell<HashMap<(usize, usize), T>>, by_node: HashMap<(usize, usize), usize>, up: HashMap<usize, Node<'a>>, names: HashSet<String>, under: Option<usize>, pub out: Graph,
}
const COMMON: &str = " add append clear close copy count decode encode end endswith extend find flush format get group groups index insert items join keys lower match next open pop popitem read readline readlines remove replace reverse run search seek send set setdefault sort split start startswith stop strip sub update upper values wait write ";

/// Keep types small: loops such as `x = (x, y)` would otherwise grow them without end.
fn trim(t: T, d: usize) -> T {
    let all = |v: Vec<T>| if d == 0 { vec![] } else { v.into_iter().take(12).map(|x| trim(x, d - 1)).collect() };
    let mut o: T = vec![]; for a in t { let a = match a { Ext(n, v) => Ext(n, all(v)), Tup(v) => Tup(all(v)), a => a }; if !o.contains(&a) { o.push(a) } if o.len() >= 12 { break } } o
}

impl<'a> Python<'a> {
    pub fn new(src: &'a [Source], base: usize) -> Self { Python { src, mods: vec![], by_mod: HashMap::new(), defs: vec![], classes: vec![], base, by_name: HashMap::new(), memo: RefCell::default(), busy: RefCell::default(), depth: RefCell::new(0), cut: RefCell::new(0), temp: RefCell::default(), by_node: HashMap::new(), up: HashMap::new(), names: HashSet::new(), under: None, out: Graph::default() } }
    fn text(&self, m: usize, n: Node) -> &'a str { &self.src[self.mods[m].file].text[n.byte_range()] }

    pub fn run(mut self) -> Graph {
        let src = self.src; let mut roots = vec![];
        for (f, s) in src.iter().enumerate() { if s.lang == Lang::Python && let Some(t) = &s.tree {
            let p = s.path.trim_end_matches(".py").replace('/', "."); let package = p.ends_with(".__init__") || p == "__init__"; let name = p.trim_end_matches("__init__").trim_end_matches('.').to_string();
            if t.root_node().has_error() { self.out.broken.push(f); }
            self.by_mod.insert(name.clone(), self.mods.len()); roots.push((self.mods.len(), t.root_node())); self.mods.push(Module { file: f, name, package, scope: Scope::default() });
        } }
        for (_, r) in &roots { let mut st = vec![*r]; while let Some(n) = st.pop() { for k in kids(n) { self.up.insert(k.id(), n); st.push(k) } } }
        for (m, r) in &roots { let mut s = Scope::default(); self.scan(*r, At { module: *m, func: None, class: None }, &mut s); self.mods[*m].scope = s; }
        for (i, d) in self.defs.iter().enumerate() { let n = &self.out.funcs[i].name; if d.class.is_some() { self.by_name.entry(n.clone()).or_default().push(i); } }
        self.names = self.out.funcs.iter().map(|f| f.name.clone()).collect();
        self.by_node = self.defs.iter().enumerate().map(|(i, d)| ((d.module, d.node.id()), i)).collect();
        for (m, r) in roots { self.walk(r, At { module: m, func: None, class: None }); }
        self.out
    }

    // ---------------------------------------------------------------- names bound in a scope
    fn scan(&mut self, n: Node<'a>, at: At, sc: &mut Scope<'a>) { for k in kids(n) { self.stmt(k, at, sc) } }
    fn put(sc: &mut Scope<'a>, s: &str, b: Bind<'a>) { sc.names.entry(s.into()).or_default().push(b); }
    fn stmt(&mut self, k: Node<'a>, at: At, sc: &mut Scope<'a>) {
        let m = at.module;
        match k.kind() {
            "decorated_definition" => { let d: Vec<String> = kids(k).into_iter().filter(|x| x.kind() == "decorator").map(|x| self.text(m, x).trim_start_matches('@').trim().split('(').next().unwrap_or("").to_string()).collect(); if let Some(x) = fld(k, "definition") { if x.kind() == "function_definition" { self.def(x, k, at, sc, d) } else { self.class(x, at, sc) } } }
            "function_definition" => self.def(k, k, at, sc, vec![]), "class_definition" => self.class(k, at, sc),
            "import_statement" => for x in kids(k) { match x.kind() { "aliased_import" => if let (Some(a), Some(b)) = (fld(x, "name"), fld(x, "alias")) { Self::put(sc, self.text(m, b), Bind::Import(self.text(m, a).into(), None)) }, _ => { let s = self.text(m, x); let first = s.split('.').next().unwrap_or(s); Self::put(sc, first, Bind::Import(first.into(), None)) } } },
            "import_from_statement" => { let Some(mn) = fld(k, "module_name") else { return }; let from = self.absolute(m, self.text(m, mn)); for x in kids(k) { if x == mn { continue } match x.kind() {
                "aliased_import" => if let (Some(a), Some(b)) = (fld(x, "name"), fld(x, "alias")) { Self::put(sc, self.text(m, b), Bind::Import(from.clone(), Some(self.text(m, a).into()))) }, "wildcard_import" => { sc.stars.push(from.clone()); } "dotted_name" => { let s = self.text(m, x); Self::put(sc, s, Bind::Import(from.clone(), Some(s.into()))) } _ => {} } } }
            "expression_statement" => for x in kids(k) { self.stmt(x, at, sc) },
            "assignment" => { if let Some(l) = fld(k, "left") { let r = fld(k, "right"); match (fld(k, "type"), r) { (Some(t), r) => { if l.kind() == "identifier" { Self::put(sc, self.text(m, l), Bind::Typed(t, r)) } } (None, Some(r)) => self.target(l, r, &[], 0, m, sc), _ => {} } } if let Some(r) = fld(k, "right") { self.exprs(r, at, sc) } }
            "for_statement" => { if let (Some(l), Some(r)) = (fld(k, "left"), fld(k, "right")) { self.target(l, r, &[], 1, m, sc); } for x in kids(k) { if !matches!(x.kind(), "identifier") { self.stmt(x, at, sc) } } }
            "with_statement" => { for x in kids(k) { if x.kind() == "with_clause" { for w in kids(x) { let v = fld(w, "value").unwrap_or(w); if v.kind() == "as_pattern" { let ks = kids(v); if let (Some(e), Some(t)) = (ks.first(), ks.get(1)) && let Some(id) = kids(*t).first() && id.kind() == "identifier" { Self::put(sc, self.text(m, *id), Bind::With(*e)) } } } } else { self.stmt(x, at, sc) } } }
            "except_clause" => { for x in kids(k) { if x.kind() == "as_pattern" { let ks = kids(x); if let (Some(e), Some(t)) = (ks.first(), ks.get(1)) { let id = kids(*t).first().copied().unwrap_or(*t); Self::put(sc, self.text(m, id), Bind::Caught(*e)) } } else { self.stmt(x, at, sc) } } }
            "block" | "if_statement" | "elif_clause" | "else_clause" | "try_statement" | "finally_clause" | "while_statement" | "match_statement" | "case_clause" | "except_group_clause" => self.scan(k, at, sc),
            _ => self.exprs(k, at, sc),
        }
    }
    /// Names bound inside expressions: walrus and comprehensions (kept in the same scope, which is close enough).
    fn exprs(&mut self, n: Node<'a>, at: At, sc: &mut Scope<'a>) {
        if n.kind() == "named_expression" && let (Some(l), Some(r)) = (fld(n, "name"), fld(n, "value")) { Self::put(sc, self.text(at.module, l), Bind::Value(r)) }
        if n.kind() == "for_in_clause" && let (Some(l), Some(r)) = (fld(n, "left"), fld(n, "right")) { self.target(l, r, &[], 1, at.module, sc) }
        if n.kind() != "lambda" { for k in kids(n) { self.exprs(k, at, sc) } }
    }
    fn target(&self, l: Node<'a>, r: Node<'a>, path: &[usize], each: u8, m: usize, sc: &mut Scope<'a>) {
        match l.kind() {
            "identifier" => { let s = self.text(m, l); Self::put(sc, s, if each == 1 { Bind::Each(r, path.to_vec()) } else if path.is_empty() { Bind::Value(r) } else { Bind::Part(r, path.to_vec()) }) }
            "pattern_list" | "tuple_pattern" | "list_pattern" => for (i, k) in kids(l).into_iter().enumerate() { let mut p = path.to_vec(); p.push(i); self.target(k, r, &p, each, m, sc) }, _ => {}
        }
    }
    fn absolute(&self, m: usize, s: &str) -> String {
        let dots = s.chars().take_while(|c| *c == '.').count(); let rest = s.trim_start_matches('.').trim(); if dots == 0 { return rest.into() }
        let mut p: Vec<&str> = self.mods[m].name.split('.').collect(); let cut = dots - self.mods[m].package as usize; p.truncate(p.len().saturating_sub(cut)); if !rest.is_empty() { p.push(rest) } p.join(".")
    }
    fn def(&mut self, n: Node<'a>, outer: Node<'a>, at: At, sc: &mut Scope<'a>, deco: Vec<String>) {
        let m = at.module; let f = self.mods[m].file; let i = self.defs.len(); let name = fld(n, "name").map_or("", |x| self.text(m, x)).to_string();
        let up = match (at.class, at.func) { (Some(c), _) => self.classes[c].name.clone() + ".", (_, Some(p)) => self.out.funcs[p].qual.clone() + ".", _ => String::new() };
        let sig = &self.src[f].text[n.start_byte()..fld(n, "body").map_or(n.end_byte(), |b| b.start_byte())]; let body = fld(n, "body");
        let doc = body.and_then(|b| kids(b).into_iter().next()).filter(|x| x.kind() == "expression_statement").and_then(|x| kids(x).into_iter().next()).filter(|x| x.kind() == "string").map(|x| self.text(m, x).trim_matches(|c: char| "\"'rRuUbB".contains(c)).trim().to_string()).unwrap_or_default();
        self.out.funcs.push(graph::Func { file: f, qual: up + &name, name: name.clone(), line: fld(n, "name").map_or(row(n), row), start: row(outer), end: n.end_position().row + 1, sig: squeeze(sig.trim().trim_end_matches(':'), 160), doc, bytes: (outer.start_byte(), n.end_byte()), note: if deco.iter().any(|d| !matches!(d.as_str(), "staticmethod" | "classmethod" | "property") && !d.ends_with("contextmanager") && !d.ends_with("wraps") && !d.contains("cache") && !d.ends_with("overload")) { format!("has the decorator @{}, which may register or call it", deco[0]) } else { String::new() }, of: None, method: at.class.is_some() });
        let ps = fld(n, "parameters").map(kids).unwrap_or_default(); let first = ps.first().map(|p| if p.kind() == "identifier" { *p } else { kids(*p).first().copied().unwrap_or(*p) }).map(|p| self.text(m, p).to_string());
        self.defs.push(Def { node: n, module: m, class: at.class, parent: at.func, scope: Scope::default(), deco, first });
        Self::put(sc, &name, Bind::Fn(i));
        let me = At { module: m, func: Some(i), class: None }; let mut s = Scope::default();
        for p in ps { match p.kind() {
            "typed_parameter" => if let (Some(x), Some(t)) = (kids(p).first().copied(), fld(p, "type")) { if x.kind() == "identifier" { Self::put(&mut s, self.text(m, x), Bind::Typed(t, None)) } else if let Some(id) = kids(x).first() { Self::put(&mut s, self.text(m, *id), Bind::Unknown) } },
            "typed_default_parameter" => if let (Some(x), Some(t)) = (fld(p, "name"), fld(p, "type")) { Self::put(&mut s, self.text(m, x), Bind::Typed(t, fld(p, "value"))) },
            "default_parameter" => if let (Some(x), Some(v)) = (fld(p, "name"), fld(p, "value")) { Self::put(&mut s, self.text(m, x), if v.kind() == "none" { Bind::Unknown } else { Bind::Value(v) }) },
            "identifier" => Self::put(&mut s, self.text(m, p), Bind::Unknown), "list_splat_pattern" | "dictionary_splat_pattern" => if let Some(id) = kids(p).first() { Self::put(&mut s, self.text(m, *id), Bind::Unknown) }, _ => {} } }
        if let Some(b) = body { self.scan(b, me, &mut s); if at.class.is_some() { self.self_attrs(b, i, at.class.unwrap()); } }
        self.defs[i].scope = s;
    }
    /// `self.x = value` in methods gives the class an attribute x.
    fn self_attrs(&mut self, n: Node<'a>, d: usize, c: usize) {
        for k in kids(n) {
            if k.kind() == "assignment" && let Some(l) = fld(k, "left") {
                let mut todo = vec![(l, vec![])];
                while let Some((l, path)) = todo.pop() {
                    if l.kind() == "attribute" && let (Some(o), Some(a)) = (fld(l, "object"), fld(l, "attribute")) && Some(self.text(self.defs[d].module, o)) == self.defs[d].first.as_deref() {
                        let nm = self.text(self.defs[d].module, a).to_string(); let r = fld(k, "right");
                        let b = match (fld(k, "type"), r) { (Some(t), r) => Bind::Typed(t, r), (_, Some(r)) if path.is_empty() => Bind::Value(r), (_, Some(r)) => Bind::Part(r, path.clone()), _ => continue }; self.classes[c].attrs.entry(nm).or_default().push((b, d));
                    } else if matches!(l.kind(), "pattern_list" | "tuple_pattern") { for (i, x) in kids(l).into_iter().enumerate() { let mut p = path.clone(); p.push(i); todo.push((x, p)) } }
                }
            }
            if !matches!(k.kind(), "function_definition" | "class_definition") { self.self_attrs(k, d, c) }
        }
    }
    fn class(&mut self, n: Node<'a>, at: At, sc: &mut Scope<'a>) {
        let m = at.module; let name = fld(n, "name").map_or("", |x| self.text(m, x)).to_string(); let c = self.classes.len(); Self::put(sc, &name, Bind::Class(c));
        let bases = fld(n, "superclasses").map(kids).unwrap_or_default().into_iter().filter(|k| k.kind() != "keyword_argument").collect();
        let f = self.mods[m].file; let body = fld(n, "body"); let doc = body.and_then(|b| kids(b).into_iter().next()).filter(|x| x.kind() == "expression_statement").and_then(|x| kids(x).into_iter().next()).filter(|x| x.kind() == "string").map(|x| self.text(m, x).trim_matches(|c: char| "\"'rRuUbB".contains(c)).trim().to_string()).unwrap_or_default();
        self.out.types.push(graph::Func { file: f, name: name.clone(), qual: name.clone(), line: fld(n, "name").map_or(row(n), row), start: row(n), end: n.end_position().row + 1, sig: squeeze(self.src[f].text[n.start_byte()..body.map_or(n.end_byte(), |b| b.start_byte())].trim().trim_end_matches(':'), 160), doc, bytes: (n.start_byte(), n.end_byte()), ..Default::default() });
        self.classes.push(Class { name, module: m, func: at.func, bases, scope: Scope::default(), attrs: HashMap::new() });
        let mut s = Scope::default(); if let Some(b) = fld(n, "body") { self.scan(b, At { module: m, func: at.func, class: Some(c) }, &mut s); } self.classes[c].scope = s;
    }

    // ---------------------------------------------------------------- what is it?
    fn add(v: &mut T, w: T) { for a in w { if !v.contains(&a) && v.len() < 12 { v.push(a) } } }
    fn module(&self, s: &str, from: usize) -> Option<usize> {
        if let Some(i) = self.by_mod.get(s) { return Some(*i) }
        // scripts import their neighbours; packages may live below a folder like src/
        let me = &self.mods[from].name; let mut up = me.as_str();
        while let Some((d, _)) = up.rsplit_once('.') { if let Some(i) = self.by_mod.get(&format!("{d}.{s}")) { return Some(*i) } up = d; }
        None
    }
    fn import(&self, from: &str, what: &Option<String>, m: usize) -> T {
        let Some(w) = what else { return match self.module(from, m) { Some(i) => vec![Mod(i)], None => { // `import a.b` binds a
            vec![Ext(from.into(), vec![])] } } };
        if let Some(i) = self.module(from, m) { let v = self.member(i, w); if !v.is_empty() { return v } let full = format!("{}.{w}", self.mods[i].name); if let Some(j) = self.by_mod.get(full.trim_start_matches('.')) { return vec![Mod(*j)] } return vec![] }
        if let Some(j) = self.module(&format!("{from}.{w}"), m) { return vec![Mod(j)] }
        vec![Ext(w.clone(), vec![])]
    }
    fn member(&self, m: usize, s: &str) -> T { self.guard((usize::MAX - m, s.as_ptr() as usize), || self.in_scope(&self.mods[m].scope, s, At { module: m, func: None, class: None }).unwrap_or_default()) }
    fn guard(&self, key: (usize, usize), f: impl FnOnce() -> T) -> T {
        if *self.depth.borrow() > 60 || !self.busy.borrow_mut().insert(key) { *self.cut.borrow_mut() += 1; return vec![] }
        *self.depth.borrow_mut() += 1; let r = f(); *self.depth.borrow_mut() -= 1; self.busy.borrow_mut().remove(&key); r
    }
    fn in_scope(&self, sc: &Scope<'a>, s: &str, at: At) -> Option<T> {
        if let Some(b) = sc.names.get(s) { let mut v = vec![]; for x in b { Self::add(&mut v, self.bind(x, at)) } return Some(v) }
        for st in &sc.stars { if let Some(i) = self.module(st, at.module) { let v = self.member(i, s); if !v.is_empty() { return Some(v) } } }
        None
    }
    fn name(&self, s: &str, at: At) -> T {
        if let Some(c) = at.class && let Some(v) = self.in_scope(&self.classes[c].scope, s, at) { return v }
        let mut f = at.func;
        while let Some(i) = f {
            let d = &self.defs[i];
            if let Some(c) = d.class && d.first.as_deref() == Some(s) && !d.deco.iter().any(|x| x == "staticmethod") && d.scope.names.get(s).is_none_or(|b| b.iter().all(|x| matches!(x, Bind::Unknown))) { return vec![if d.deco.iter().any(|x| x == "classmethod") || self.out.funcs[i].name == "__new__" { Class(c) } else { Inst(c) }] }
            if let Some(v) = self.in_scope(&d.scope, s, At { module: at.module, func: Some(i), class: None }) { return v }
            f = d.parent;
        }
        let top = At { module: at.module, func: None, class: None };
        if let Some(v) = self.in_scope(&self.mods[at.module].scope, s, top) { return v }
        match s { "str" | "int" | "float" | "bool" | "bytes" | "list" | "dict" | "set" | "tuple" | "open" | "super" | "type" | "isinstance" | "len" | "print" | "sorted" | "zip" | "enumerate" | "reversed" | "iter" | "next" | "range" | "min" | "max" | "sum" | "any" | "all" | "map" | "filter" | "getattr" | "repr" | "object" | "frozenset" | "bytearray" | "abs" | "round" => vec![Ext(s.into(), vec![])], _ => vec![] }
    }
    fn bind(&self, b: &Bind<'a>, at: At) -> T {
        match b {
            Bind::Fn(i) => vec![Func(*i)], Bind::Class(c) => vec![Class(*c)], Bind::Import(a, w) => self.import(a, w, at.module), Bind::Value(n) => self.ty(*n, at),
            Bind::Typed(t, v) => { let mut x = self.ann(*t, at); if let Some(v) = v && v.kind() != "none" && (x.is_empty() || matches!(x.first(), Some(Ext(..)))) { let y = self.ty(*v, at); if x.is_empty() { x = y } } x }
            Bind::Each(n, p) => { let t = self.ty(*n, at); self.dig(self.item(&t), p) } Bind::Part(n, p) => { if matches!(n.kind(), "expression_list" | "tuple") && let Some(k) = kids(*n).get(p[0]) { return self.dig(self.ty(*k, at), &p[1..]) } self.dig(self.ty(*n, at), p) }
            Bind::With(n) => { let t = self.ty(*n, at); let mut v = vec![]; for a in &t { if let Inst(c) = a { match self.method(*c, "__enter__") { Some(i) => { let r = self.ret(i, Some(*c)); Self::add(&mut v, if r.is_empty() { vec![a.clone()] } else { r }) } None => Self::add(&mut v, vec![a.clone()]) } } else { Self::add(&mut v, vec![a.clone()]) } } v }
            Bind::Caught(n) => { let mut v = vec![]; for a in if n.kind() == "tuple" { kids(*n).into_iter().flat_map(|k| self.ty(k, at)).collect::<T>() } else { self.ty(*n, at) } { if let Class(c) = a { v.push(Inst(c)) } } v }
            Bind::Unknown => vec![],
        }
    }
    fn dig(&self, mut t: T, p: &[usize]) -> T { for i in p { let mut v = vec![]; for a in t { match a { Tup(x) => Self::add(&mut v, x.get(*i).cloned().unwrap_or_default()), Ext(n, x) if matches!(n.as_str(), "list" | "tuple" | "Iter") => Self::add(&mut v, x.first().cloned().unwrap_or_default()), _ => {} } } t = v } t }
    fn item(&self, t: &T) -> T {
        let mut v = vec![];
        for a in t { match a { Ext(n, x) => Self::add(&mut v, match n.as_str() { "str" => vec![Ext("str".into(), vec![])], _ => x.first().cloned().unwrap_or_default() }), Tup(x) => for y in x { Self::add(&mut v, y.clone()) }, Inst(c) => if let Some(i) = self.method(*c, "__iter__") { let r = self.ret(i, Some(*c)); let mut w = vec![]; for b in &r { if let Inst(d) = b { if let Some(j) = self.method(*d, "__next__") { Self::add(&mut w, self.ret(j, Some(*d))) } } else { Self::add(&mut w, self.item(&vec![b.clone()])) } } Self::add(&mut v, w) }, _ => {} } } v
    }
    /// A type annotation: what an instance of it is.
    fn ann(&self, n: Node<'a>, at: At) -> T { self.guard((usize::MAX / 4 + self.mods[at.module].file, n.id()), || trim(self.ann_(n, at), 3)) }
    fn ann_(&self, n: Node<'a>, at: At) -> T {
        let m = at.module;
        match n.kind() {
            "type" | "parenthesized_expression" => kids(n).first().map_or(vec![], |k| self.ann(*k, at)),
            "string" => { let s = self.text(m, n).trim_matches(|c| c == '"' || c == '\''); self.ann_text(s, at) }
            "binary_operator" | "union_type" => { let mut v = vec![]; for k in kids(n) { Self::add(&mut v, self.ann(k, at)) } v }
            "none" => vec![],
            "generic_type" | "subscript" => {
                let ks = kids(n); let head = ks.first().map_or("", |k| self.text(m, *k)).rsplit('.').next().unwrap_or(""); let args: Vec<Node> = if n.kind() == "subscript" { ks[1..].to_vec() } else { ks.get(1).map(|k| kids(*k)).unwrap_or_default() };
                let av: Vec<T> = args.iter().map(|k| self.ann(*k, at)).collect();
                match head { "Optional" | "Union" | "Final" | "ClassVar" | "Annotated" | "Required" | "NotRequired" => { let mut v = vec![]; for (i, a) in av.into_iter().enumerate() { if head != "Annotated" || i == 0 { Self::add(&mut v, a) } } v }
                    "Type" | "type" => av.into_iter().flatten().filter_map(|a| if let Inst(c) = a { Some(Class(c)) } else { None }).collect(), "Tuple" | "tuple" => if args.last().is_some_and(|k| self.text(m, *k) == "...") { vec![Ext("tuple".into(), av)] } else { vec![Tup(av)] },
                    "Callable" => vec![Ext("callable".into(), av.last().cloned().into_iter().collect())], "Dict" | "dict" | "Mapping" | "MutableMapping" | "defaultdict" | "OrderedDict" => vec![Ext("dict".into(), av)], "Literal" => vec![Ext("str".into(), vec![])],
                    "List" | "list" | "Sequence" | "Iterable" | "Iterator" | "Set" | "set" | "FrozenSet" | "frozenset" | "Collection" | "deque" | "MutableSequence" | "Generator" | "AbstractSet" | "AsyncIterator" | "AsyncIterable" => vec![Ext("list".into(), av)],
                    "ContextManager" | "AbstractContextManager" => av.into_iter().next().unwrap_or_default(), _ => ks.first().map_or(vec![], |k| self.ann(*k, at)) }
            }
            _ => self.instances(self.ty(n, at)),
        }
    }
    fn instances(&self, t: T) -> T { t.into_iter().filter_map(|a| match a { Class(c) => Some(Inst(c)), Ext(n, x) if n != "TypeVar" && n != "Any" => Some(Ext(match n.as_str() { "Text" => "str".into(), "List" => "list".into(), "Dict" => "dict".into(), _ => n }, x)), Inst(_) | Tup(_) => Some(a), _ => None }).collect() }
    fn ann_text(&self, s: &str, at: At) -> T {
        let s = s.trim(); let split = |s: &str, by: char| -> Vec<String> { let (mut d, mut v, mut c) = (0, vec![], String::new()); for ch in s.chars() { match ch { '[' => d += 1, ']' => d -= 1, _ => {} } if ch == by && d == 0 { v.push(std::mem::take(&mut c)) } else { c.push(ch) } } v.push(c); v };
        let u = split(s, '|'); if u.len() > 1 { let mut v = vec![]; for x in u { Self::add(&mut v, self.ann_text(&x, at)) } return v }
        if let Some((h, r)) = s.split_once('[') { let a: Vec<T> = split(r.trim_end_matches(']'), ',').iter().map(|x| self.ann_text(x.trim_matches(['"', '\'', ' ']), at)).collect(); return match h.rsplit('.').next().unwrap_or(h) { "Optional" | "Union" => { let mut v = vec![]; for x in a { Self::add(&mut v, x) } v } "Type" | "type" => a.into_iter().flatten().filter_map(|a| if let Inst(c) = a { Some(Class(c)) } else { None }).collect(), "Tuple" | "tuple" => vec![Tup(a)], "Dict" | "dict" | "Mapping" | "MutableMapping" => vec![Ext("dict".into(), a)], "Callable" => vec![Ext("callable".into(), a.last().cloned().into_iter().collect())], "List" | "list" | "Sequence" | "Iterable" | "Iterator" | "Set" | "set" | "Generator" | "Collection" => vec![Ext("list".into(), a)], h => self.ann_text(h, at) } }
        if s == "None" || s.is_empty() { return vec![] }
        let mut p = s.split('.'); let mut t = self.name(p.next().unwrap(), at); for x in p { t = self.attr(&t, x) } self.instances(t)
    }
    fn mro(&self, c: usize) -> Vec<usize> {
        let mut v = vec![c]; let mut i = 0;
        while i < v.len() && v.len() < 40 { let k = &self.classes[v[i]]; let at = At { module: k.module, func: k.func, class: None }; for b in &k.bases { let b = if b.kind() == "subscript" { kids(*b)[0] } else { *b }; for a in self.ty(b, at) { if let Class(x) = a && !v.contains(&x) { v.push(x) } } } i += 1 } v
    }
    /// Does the class inherit from something outside the project?
    fn foreign(&self, c: usize) -> bool { self.mro(c).iter().any(|k| { let k = &self.classes[*k]; let at = At { module: k.module, func: k.func, class: None }; k.bases.iter().any(|b| { let b = if b.kind() == "subscript" { kids(*b)[0] } else { *b }; let t = self.ty(b, at); !t.iter().any(|a| matches!(a, Class(_))) && !matches!(t.first(), Some(Ext(n, _)) if matches!(n.as_str(), "object" | "Protocol" | "Generic" | "ABC" | "Exception")) }) }) }
    fn method(&self, c: usize, s: &str) -> Option<usize> { self.mro(c).into_iter().find_map(|k| self.own(k, s)) }
    fn own(&self, k: usize, s: &str) -> Option<usize> { self.classes[k].scope.names.get(s)?.iter().rev().find_map(|b| if let Bind::Fn(i) = b { Some(*i) } else { None }) }
    fn class_at(&self, k: usize) -> At { At { module: self.classes[k].module, func: self.classes[k].func, class: Some(k) } }
    fn attr_of(&self, c: usize, s: &str, inst: bool) -> T {
        for k in self.mro(c) {
            let cl = &self.classes[k];
            if let Some(b) = cl.scope.names.get(s) {
                let mut v = vec![];
                for x in b.iter().rev() { match x { Bind::Fn(i) => { let d = &self.defs[*i]; if d.deco.iter().any(|x| x.ends_with("property")) && inst { Self::add(&mut v, self.ret(*i, Some(c))) } else if d.deco.iter().any(|x| x.ends_with(".setter")) { continue } else { Self::add(&mut v, vec![Bound(*i)]) } } _ => Self::add(&mut v, self.bind(x, self.class_at(k))) } }
                if !v.is_empty() { return v }
            }
            if let Some(b) = cl.attrs.get(s) { let mut v = vec![]; for (x, d) in b { Self::add(&mut v, self.bind(x, At { module: cl.module, func: Some(*d), class: None })) } if !v.is_empty() { return v } }
        }
        vec![]
    }
    fn attr(&self, t: &T, s: &str) -> T {
        let mut v = vec![];
        for a in t { match a {
            Mod(m) => { let x = self.member(*m, s); if x.is_empty() { let full = format!("{}.{s}", self.mods[*m].name); if let Some(j) = self.by_mod.get(&full) { Self::add(&mut v, vec![Mod(*j)]) } } else { Self::add(&mut v, x) } }
            Inst(c) => Self::add(&mut v, self.attr_of(*c, s, true)), Class(c) => Self::add(&mut v, self.attr_of(*c, s, false)),
            Ext(n, x) => { let r = match (n.as_str(), s) { ("dict", "get" | "pop" | "setdefault") => Ext("fn".into(), vec![x.get(1).cloned().unwrap_or_default()]), ("dict", "items") => Ext("fn".into(), vec![vec![Ext("list".into(), vec![vec![Tup(vec![x.first().cloned().unwrap_or_default(), x.get(1).cloned().unwrap_or_default()])]])]]), ("dict", "values") => Ext("fn".into(), vec![vec![Ext("list".into(), vec![x.get(1).cloned().unwrap_or_default()])]]), ("list" | "deque", "pop" | "popleft") => Ext("fn".into(), vec![x.first().cloned().unwrap_or_default()]), ("str", "split" | "splitlines" | "rsplit") => Ext("fn".into(), vec![vec![Ext("list".into(), vec![vec![Ext("str".into(), vec![])]])]]), ("str", _) => Ext("fn".into(), vec![vec![Ext("str".into(), vec![])]]), _ => Ext(s.into(), vec![]) }; Self::add(&mut v, vec![r]) }
            _ => {} } } v
    }
    fn ret(&self, i: usize, recv: Option<usize>) -> T {
        let d = &self.defs[i]; let at = At { module: d.module, func: Some(i), class: None };
        if d.deco.iter().any(|x| x.ends_with("contextmanager")) && let Some(t) = fld(d.node, "return_type") { return self.item(&self.ann(t, at)) }
        if let Some(t) = fld(d.node, "return_type") { let s = self.text(d.module, t).trim_matches('"').to_string(); if let Some(c) = recv && (s == "Self" || s.ends_with(".Self") || s == "te.Self") { return vec![Inst(c)] } if s == "None" { return vec![Ext("None".into(), vec![])] } let v = self.ann(t, At { func: d.parent, class: d.class, ..at }); if !v.is_empty() { return v } }
        let key = (usize::MAX / 2 + i, 0); if let Some(v) = self.memo.borrow().get(&key).or(self.temp.borrow().get(&key)) { return v.clone() }
        let c = *self.cut.borrow(); let v = self.guard((usize::MAX / 2 + i, 0), || { let mut v = vec![]; let mut st: Vec<Node> = fld(d.node, "body").into_iter().collect(); let mut gen_ = false;
            while let Some(n) = st.pop() { match n.kind() { "return_statement" => if let Some(k) = kids(n).first() { Self::add(&mut v, self.ty(*k, at)) }, "function_definition" | "class_definition" | "lambda" => {} "yield" => { gen_ = true; if let Some(k) = kids(n).first() { Self::add(&mut v, self.ty(*k, at)) } } _ => st.extend(kids(n)) } }
            if gen_ && !d.deco.iter().any(|x| x.ends_with("contextmanager")) { vec![Ext("list".into(), vec![v])] } else { v } });
        self.keep(key, &v, c == *self.cut.borrow()); v
    }
    fn called(&self, t: &T, n: Node<'a>, at: At) -> T {
        let mut v = vec![];
        // str.__new__(cls, ..) makes a cls
        if !t.iter().any(|a| matches!(a, Func(_) | Bound(_))) && let Some(f) = fld(n, "function") && f.kind() == "attribute" && fld(f, "attribute").is_some_and(|a| self.text(at.module, a) == "__new__") && let Some(a) = fld(n, "arguments").and_then(|a| kids(a).into_iter().next()) { for c in self.ty(a, at) { if let Class(c) = c { Self::add(&mut v, vec![Inst(c)]) } } if !v.is_empty() { return v } }
        for a in t { match a { Func(i) | Bound(i) => { let recv = fld(n, "function").filter(|f| f.kind() == "attribute").and_then(|f| fld(f, "object")).and_then(|o| self.ty(o, at).into_iter().find_map(|x| if let Inst(c) | Class(c) = x { Some(c) } else { None })); Self::add(&mut v, self.ret(*i, recv)) } Class(c) => Self::add(&mut v, vec![Inst(*c)]), Inst(c) => if let Some(i) = self.method(*c, "__call__") { Self::add(&mut v, self.ret(i, Some(*c))) },
            Ext(n2, x) => { let arg = || fld(n, "arguments").and_then(|a| kids(a).into_iter().next()); let r = match n2.as_str() { "fn" | "callable" => x.first().cloned().unwrap_or_default(), "list" | "sorted" | "reversed" | "set" | "tuple" | "iter" | "frozenset" | "filter" | "deque" => vec![Ext("list".into(), vec![arg().map_or(vec![], |a| self.item(&self.ty(a, at)))])], "next" | "min" | "max" => arg().map_or(vec![], |a| self.item(&self.ty(a, at))), "enumerate" => vec![Ext("list".into(), vec![vec![Tup(vec![vec![Ext("int".into(), vec![])], arg().map_or(vec![], |a| self.item(&self.ty(a, at)))])]])], "zip" => vec![Ext("list".into(), vec![vec![Tup(fld(n, "arguments").map(kids).unwrap_or_default().into_iter().map(|a| self.item(&self.ty(a, at))).collect())]])], "getattr" | "cast" if n2 == "getattr" => vec![], "cast" => arg().map_or(vec![], |a| self.ann(a, at)), "copy" | "deepcopy" => arg().map_or(vec![], |a| self.ty(a, at)), "partial" => arg().map_or(vec![], |a| self.ty(a, at)), "type" => arg().map_or(vec![], |a| self.ty(a, at)).into_iter().filter_map(|a| if let Inst(c) = a { Some(Class(c)) } else { None }).collect(), "str" | "repr" => vec![Ext("str".into(), vec![])], "len" | "int" => vec![Ext("int".into(), vec![])], "dict" => vec![Ext("dict".into(), vec![])], s if s.starts_with(char::is_uppercase) => vec![Ext(s.into(), vec![])], _ => vec![Ext("?".into(), vec![])] }; Self::add(&mut v, r) }
            _ => {} } } v
    }
    fn ty(&self, n: Node<'a>, at: At) -> T {
        let key = (self.mods[at.module].file, n.id()); if let Some(v) = self.memo.borrow().get(&key).or(self.temp.borrow().get(&key)) { return v.clone() }
        let c = *self.cut.borrow(); let v = trim(self.guard(key, || self.ty_(n, at)), 3); self.keep(key, &v, c == *self.cut.borrow()); v
    }
    /// An answer that ran into a cycle is only good for the question being worked on.
    fn keep(&self, key: (usize, usize), v: &T, whole: bool) {
        let top = self.busy.borrow().is_empty();
        if whole || top { self.memo.borrow_mut().insert(key, v.clone()); } else { self.temp.borrow_mut().insert(key, v.clone()); }
        if top { self.temp.borrow_mut().clear(); }
    }
    fn ty_(&self, n: Node<'a>, at: At) -> T {
        let m = at.module; let x = |s: &str| vec![Ext(s.into(), vec![])];
        match n.kind() {
            "identifier" => { let s = self.text(m, n); if let Some(v) = self.narrowed(n, s, at) { return v } self.name(s, at) }
            "attribute" => { let (Some(o), Some(a)) = (fld(n, "object"), fld(n, "attribute")) else { return vec![] }; if let Some(v) = self.narrowed(n, self.text(m, n), at) { return v } let full = self.text(m, n); if o.kind() == "identifier" || o.kind() == "attribute" { let t = self.ty(o, at); if t.is_empty() || matches!(t.first(), Some(Ext(..))) { if let Some(i) = self.by_mod.get(full) { return vec![Mod(*i)] } } } self.attr(&self.ty(o, at), self.text(m, a)) }
            "call" => { let Some(f) = fld(n, "function") else { return vec![] }; if self.text(m, f) == "super" { return self.super_(at).into_iter().map(Inst).collect() } let t = self.ty(f, at); self.called(&t, n, at) }
            "string" | "concatenated_string" => x("str"), "integer" => x("int"), "float" => x("float"), "true" | "false" | "comparison_operator" | "not_operator" => x("bool"),
            "list" | "set" | "tuple" | "expression_list" => { let v: Vec<T> = kids(n).into_iter().map(|k| self.ty(k, at)).collect(); if matches!(n.kind(), "tuple" | "expression_list") { return vec![Tup(v)] } let mut a = vec![]; for t in v { Self::add(&mut a, t) } vec![Ext("list".into(), vec![a])] }
            "dictionary" => { let (mut a, mut b) = (vec![], vec![]); for k in kids(n) { if k.kind() == "pair" { if let (Some(p), Some(q)) = (fld(k, "key"), fld(k, "value")) { Self::add(&mut a, self.ty(p, at)); Self::add(&mut b, self.ty(q, at)) } } } vec![Ext("dict".into(), vec![a, b])] }
            "list_comprehension" | "set_comprehension" | "generator_expression" => vec![Ext("list".into(), vec![fld(n, "body").map_or(vec![], |b| self.ty(b, at))])],
            "dictionary_comprehension" => { let b = fld(n, "body"); vec![Ext("dict".into(), vec![b.and_then(|b| fld(b, "key")).map_or(vec![], |k| self.ty(k, at)), b.and_then(|b| fld(b, "value")).map_or(vec![], |k| self.ty(k, at))])] }
            "subscript" => { let v = fld(n, "value").map_or(vec![], |v| self.ty(v, at)); let s = fld(n, "subscript"); if s.is_some_and(|s| s.kind() == "slice") { return v } let mut r = vec![]; for a in &v { match a { Ext(d, x) if d == "dict" => Self::add(&mut r, x.get(1).cloned().unwrap_or_default()), Tup(x) => { let i = s.and_then(|s| self.text(m, s).parse::<usize>().ok()); match i { Some(i) => Self::add(&mut r, x.get(i).cloned().unwrap_or_default()), None => for y in x { Self::add(&mut r, y.clone()) } } } Inst(c) => if let Some(i) = self.method(*c, "__getitem__") { Self::add(&mut r, self.ret(i, Some(*c))) }, Class(_) => r.push(a.clone()), Ext(d, _) if d == "str" => r.push(a.clone()), Ext(_, x) => Self::add(&mut r, x.first().cloned().unwrap_or_default()), _ => {} } } r }
            "parenthesized_expression" | "await" => kids(n).first().map_or(vec![], |k| self.ty(*k, at)), "named_expression" => fld(n, "value").map_or(vec![], |k| self.ty(k, at)),
            "conditional_expression" => { let k = kids(n); let mut v = k.first().map_or(vec![], |a| self.ty(*a, at)); if let Some(b) = k.get(2) { Self::add(&mut v, self.ty(*b, at)) } v }
            "boolean_operator" => { let mut v = fld(n, "left").map_or(vec![], |a| self.ty(a, at)); if let Some(b) = fld(n, "right") { Self::add(&mut v, self.ty(b, at)) } v }
            "binary_operator" => { let a = fld(n, "left").map_or(vec![], |a| self.ty(a, at)); if matches!(a.first(), Some(Ext(..))) { a } else { vec![] } }
            "lambda" => vec![Ext("fn".into(), vec![fld(n, "body").map_or(vec![], |b| self.ty(b, at))])],
            _ => vec![],
        }
    }
    fn super_(&self, at: At) -> T2 { let mut f = at.func; while let Some(i) = f { if let Some(c) = self.defs[i].class { return self.mro(c).into_iter().skip(1).collect() } f = self.defs[i].parent; } vec![] }
    /// Inside `if isinstance(x, C):` or after `assert isinstance(x, C)`, x is a C.
    fn narrowed(&self, n: Node<'a>, s: &str, at: At) -> Option<T> {
        let mut k = n;
        while let Some(p) = self.up.get(&k.id()).copied() {
            if matches!(p.kind(), "function_definition" | "class_definition" | "module" | "lambda") { break }
            let test = match p.kind() { "if_statement" | "elif_clause" | "while_statement" if fld(p, "consequence").or(fld(p, "body")) == Some(k) => fld(p, "condition"), "boolean_operator" if fld(p, "right") == Some(k) && fld(p, "operator").is_some_and(|o| o.kind() == "and") => fld(p, "left"), "conditional_expression" if kids(p).first() == Some(&k) => kids(p).get(1).copied(), _ => None };
            if let Some(v) = test.and_then(|t| self.is_a(t, s, at)) { return Some(v) }
            if p.kind() == "block" { for x in kids(p).into_iter().take_while(|x| *x != k).filter(|x| x.kind() == "assert_statement") { if x.kind() == "assert_statement" && let Some(v) = kids(x).first().and_then(|t| self.is_a(*t, s, at)) { return Some(v) } }
                // if not isinstance(x, C): return
                for x in kids(p).into_iter().take_while(|x| *x != k).filter(|x| x.kind() == "if_statement" && fld(*x, "alternative").is_none()) { if let (Some(c), Some(b)) = (fld(x, "condition"), fld(x, "consequence")) && c.kind() == "not_operator" && kids(b).last().is_some_and(|l| matches!(l.kind(), "return_statement" | "raise_statement" | "continue_statement" | "break_statement")) && let Some(v) = fld(c, "argument").and_then(|t| self.is_a(t, s, at)) { return Some(v) } } }
            k = p;
        } None
    }
    fn is_a(&self, t: Node<'a>, s: &str, at: At) -> Option<T> {
        match t.kind() {
            "parenthesized_expression" => self.is_a(*kids(t).first()?, s, at), "boolean_operator" if fld(t, "operator").is_some_and(|o| o.kind() == "and") => self.is_a(fld(t, "left")?, s, at).or_else(|| self.is_a(fld(t, "right")?, s, at)),
            "call" if self.text(at.module, fld(t, "function")?) == "isinstance" => { let a = kids(fld(t, "arguments")?); if a.len() != 2 || self.text(at.module, a[0]) != s { return None } let c = if a[1].kind() == "tuple" { kids(a[1]) } else { vec![a[1]] }; let v: T = c.into_iter().flat_map(|k| self.ty(k, at)).filter_map(|a| if let Class(c) = a { Some(Inst(c)) } else { None }).collect(); if v.is_empty() { None } else { Some(v) } } _ => None }
    }

    // ---------------------------------------------------------------- calls
    fn walk(&mut self, n: Node<'a>, at: At) {
        match n.kind() {
            "function_definition" => { // defaults and annotations belong outside, the body inside
                let i = self.by_node.get(&(at.module, n.id())).copied();
                if let Some(p) = fld(n, "parameters") { self.walk(p, at) } if let (Some(i), Some(b)) = (i, fld(n, "body")) { self.walk(b, At { module: at.module, func: Some(i), class: None }) } return }
            "decorated_definition" => { let under = fld(n, "definition").and_then(|d| self.by_node.get(&(at.module, d.id())).copied());
                for k in kids(n) { let old = self.under; if k.kind() == "decorator" && under.is_some() { self.under = under } self.walk(k, at); self.under = old } return }
            "class_definition" => { let c = self.class_of(n, at); if let Some(s) = fld(n, "superclasses") { self.walk(s, at) } if let Some(b) = fld(n, "body") { self.walk(b, At { class: c, ..at }) } return }
            "call" => if let Some(f) = fld(n, "function") { self.call(n, f, at) },
            "identifier" | "attribute" => { let p = self.up.get(&n.id()).copied(); let skip = p.is_some_and(|p| (p.kind() == "call" && fld(p, "function") == Some(n)) || (p.kind() == "attribute" && fld(p, "attribute") == Some(n)) || (p.kind() == "keyword_argument" && fld(p, "name") == Some(n)) || p.kind().contains("import") || p.kind() == "dotted_name" || (p.kind() == "assignment" && fld(p, "left") == Some(n)) || p.kind().contains("parameter"));
                if !skip { for a in self.ty(n, at) { if let Func(i) | Bound(i) = a { let used = self.out.funcs[i].name == self.text(at.module, if n.kind() == "attribute" { fld(n, "attribute").unwrap_or(n) } else { n }); if used { self.edge(i, n, at, false, false) } } } } }
            _ => {}
        }
        for k in kids(n) { self.walk(k, at) }
    }
    fn class_of(&self, n: Node, at: At) -> Option<usize> { let nm = self.text(at.module, fld(n, "name")?); (0..self.classes.len()).find(|c| self.classes[*c].module == at.module && self.classes[*c].name == nm && self.classes[*c].func == at.func) }
    /// The function a line belongs to; a decorator belongs to the function below it.
    fn from(&self, at: At) -> Option<usize> { self.under.or(at.func) }
    fn edge(&mut self, to: usize, n: Node, at: At, call: bool, guess: bool) { let e = Edge { from: self.from(at).map(|f| f + self.base), file: self.mods[at.module].file, to: to + self.base, line: row(n), call, guess, off: false }; self.out.edges.push(e) }
    fn call(&mut self, n: Node<'a>, f: Node<'a>, at: At) {
        let t = self.ty(f, at); let _ = n; let mut hit = false;
        let name = self.text(at.module, if f.kind() == "attribute" { fld(f, "attribute").unwrap_or(f) } else { f }).to_string(); let line = if f.kind() == "attribute" { fld(f, "attribute").unwrap_or(f) } else { f };
        if self.names.contains(&name) { self.out.seen.insert((self.mods[at.module].file, row(line), name.clone())); }
        for a in &t { match a { Func(i) | Bound(i) => { hit = true; let i = *i; self.edge(i, line, at, true, false) } Class(c) => { hit = true; if let Some(i) = self.method(*c, "__init__") { self.edge(i, line, at, true, false) } } Inst(c) => { hit = true; if let Some(i) = self.method(*c, "__call__") { self.edge(i, line, at, true, false) } } _ => {} } }
        if !hit && t.is_empty() && f.kind() == "identifier" && self.names.contains(&name) { let x = Open { from: self.from(at).map(|f| f + self.base), file: self.mods[at.module].file, name, line: row(line) }; self.out.open.push(x); return }
        if hit || f.kind() != "attribute" { return }
        let ob = fld(f, "object"); let o = ob.map_or(vec![], |o| self.ty(o, at));
        // super().x() that none of our base classes has: it belongs to a library class
        if ob.is_some_and(|o| o.kind() == "call" && fld(o, "function").is_some_and(|g| self.text(at.module, g) == "super")) { return }
        // known to be something of the standard library or another package, or one of ours without such a method
        if o.iter().any(|a| match a { Ext(n, _) => n != "?" && (n != "object" || ob.is_some_and(|o| self.text(at.module, o) == "object")), Mod(_) | Tup(_) => true, Inst(c) | Class(c) => !self.foreign(*c), _ => false }) { return }
        let c = self.by_name.get(&name).cloned().unwrap_or_default(); if c.is_empty() { return }
        if c.len() == 1 && !COMMON.contains(&format!(" {name} ")) { self.edge(c[0], line, at, true, true) } else { let x = Open { from: self.from(at).map(|f| f + self.base), file: self.mods[at.module].file, name, line: row(line) }; self.out.open.push(x) }
    }
}
type T2 = Vec<usize>;
