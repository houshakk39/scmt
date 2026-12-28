//! C and C++: collect functions, macros and classes, then decide every call. The preprocessor is not run: every `#if`
//! branch is read, and a macro counts as a function that calls what its body names.
use crate::graph::{Edge, Func, Graph, Lang, Open, Source, fld, kids, row, squeeze};
use std::collections::{HashMap, HashSet};
use tree_sitter::Node;

pub const HEADERS: [&str; 5] = ["h", "hpp", "hh", "hxx", "inl"];
pub fn is_c(ext: &str) -> bool { HEADERS.contains(&ext) || matches!(ext, "c" | "cc" | "cpp" | "cxx" | "ino") }
/// Is this file C++? A header says so only by what is in it.
pub fn is_cpp(ext: &str, text: &str) -> bool { ext != "c" && (ext != "h" || text.lines().any(|l| { let l = l.trim_start(); ["class ", "namespace ", "template", "public:", "private:", "protected:", "using ", "virtual "].iter().any(|k| l.starts_with(k)) })) }
fn blank(o: &mut String, l: &str) { o.extend(l.chars().flat_map(|c| if c == '\n' || c == '\r' { std::iter::repeat_n(c, 1) } else { std::iter::repeat_n(' ', c.len_utf8()) })); }
/// One line without comments and strings; `inside` = a block comment is open.
pub fn bare(l: &str, inside: &mut bool) -> String {
    let b = l.as_bytes(); let (mut o, mut i) = (vec![], 0);
    while i < b.len() {
        if *inside { if b[i] == b'*' && b.get(i + 1) == Some(&b'/') { *inside = false; i += 1 } i += 1; continue }
        match b[i] { b'/' if b.get(i + 1) == Some(&b'/') => break, b'/' if b.get(i + 1) == Some(&b'*') => { *inside = true; i += 2; continue }
            q @ (b'"' | b'\'') => { i += 1; while i < b.len() && b[i] != q { if b[i] == b'\\' { i += 1 } i += 1 } o.push(b'0') } c => o.push(c) } i += 1 }
    String::from_utf8_lossy(&o).trim().into()
}
/// Rows of plain numbers (pictures, fonts) become spaces. They hold no calls, and parsing them takes gigabytes: 94 % of an LVGL demo is such rows.
fn no_data(t: &str) -> String {
    let row = |l: &str| { let l = l.trim(); l.ends_with(',') && l.split(',').all(|x| { let x = x.trim(); x.is_empty() || (x.starts_with(|c: char| c.is_ascii_digit() || c == '-') && x[1..].bytes().all(|c| c.is_ascii_alphanumeric() || c == b'.')) }) };
    let mut o = String::with_capacity(t.len()); for l in t.split_inclusive('\n') { if row(l) { o.extend(l.chars().map(|c| if c == '\n' || c == '\r' { c } else { ' ' })) } else { o.push_str(l) } } o
}
/// Macros that only disturb the parser. `nothing`: empty, or words like `inline` and `__attribute__((x))`.
/// `tags`: macros with arguments that only stand for attributes, like `GUARDED_BY(x)`.
/// `opens`: `namespace a { namespace b {`, with the names; `closes`: only `}`.
#[derive(Default, PartialEq)]
pub struct Noise { nothing: HashSet<String>, fixed: HashSet<String>, opens: HashMap<String, Vec<String>>, closes: HashSet<String>, tags: HashSet<String> }
/// The macros of one file: (name, body without comments and strings). With arguments: ("name(", body).
pub fn defines(t: &str) -> Vec<(String, String)> {
    let mut v = vec![]; if !t.contains("define") { return v } let mut inside = false; let mut l = t.lines();
    while let Some(x) = l.next() { let c = bare(x, &mut inside); let Some(d) = c.strip_prefix('#').and_then(|d| d.trim_start().strip_prefix("define")) else { continue }; let mut d = d.trim_start().to_string();
        while d.ends_with('\\') { d.pop(); let Some(y) = l.next() else { break }; d.push(' '); d += &bare(y, &mut inside) }
        let n = d.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(d.len()); if n == 0 { continue }
        if !d[n..].starts_with('(') { v.push((d[..n].to_string(), d[n..].trim().to_string())) } else if let Some(e) = d.find(')') { v.push((d[..=n].to_string(), d[e + 1..].trim().to_string())) } } v
}
pub fn noise(all: &[(String, String)]) -> Noise {
    let mut by: HashMap<&str, Vec<&str>> = HashMap::new(); for (n, b) in all { by.entry(n).or_default().push(b) } let mut o = Noise::default();
    loop { let mut new = false; for (n, v) in &by { if o.nothing.contains(*n) || n.ends_with('(') { continue }
        let quiet = v.iter().all(|b| { let (mut b, mut ok) = (*b, true); while ok && !b.is_empty() { let w = b.find(|c: char| !c.is_alphanumeric() && c != '_').unwrap_or(b.len()); let word = &b[..w]; b = b[w..].trim_start();
            if matches!(word, "__attribute__" | "__declspec" | "alignas") || word.is_empty() && b.starts_with("[[") { let (mut d, mut e) = (0, b.len()); for (i, c) in b.char_indices() { match c { '(' | '[' => d += 1, ')' | ']' => { d -= 1; if d == 0 { e = i + 1; break } } _ => {} } } b = b[e..].trim_start() }
            else { ok = matches!(word, "inline" | "static" | "extern" | "constexpr" | "noexcept" | "volatile" | "register" | "restrict" | "__restrict" | "__inline" | "__inline__" | "__forceinline" | "__always_inline" | "__cdecl" | "__stdcall" | "__extension__" | "__volatile__" | "__volatile") || o.nothing.contains(word) } } ok });
        // (a weak function is a special case of its own, and `static` has to stay visible)
        if quiet && !v.iter().any(|b| b.contains("weak")) { o.nothing.insert(n.to_string()); if v.iter().any(|b| b.split(|c: char| !c.is_alphanumeric() && c != '_').any(|w| w == "static" || o.fixed.contains(w))) { o.fixed.insert(n.to_string()); } new = true } } if !new { break } }
    // every definition is empty or one attribute, and at least one is an attribute: an empty LOG(x) stays, its argument may hold calls
    loop { let mut new = false; for (n, v) in &by { let Some(name) = n.strip_suffix('(') else { continue }; if o.tags.contains(name) { continue }
        let tag = |b: &str| { let w = b.find('(').unwrap_or(0); let word = b[..w].trim(); (matches!(word, "__attribute__" | "__declspec" | "alignas") || o.tags.contains(word)) && closing(b.as_bytes(), w) == Some(b.len() - 1) && !b.contains("weak") };
        if v.iter().all(|b| b.is_empty() || tag(b)) && v.iter().any(|b| !b.is_empty()) { o.tags.insert(name.to_string()); new = true } } if !new { break } }
    for (n, v) in &by { if o.nothing.contains(*n) || n.ends_with('(') { continue } let mut names = None; let mut close = false;
        let ok = v.iter().all(|b| { if b.is_empty() { return true } if b.chars().all(|c| c == '}' || c.is_whitespace()) { close = true; return true } if !b.ends_with('{') { return false }
            let mut w = vec![]; let fine = b.trim_end_matches('{').split('{').all(|p| { let p: Vec<&str> = p.split_whitespace().filter(|x| *x != "inline").collect(); match p[..] { ["namespace", n] => { w.push(n.to_string()); true } ["namespace"] | ["extern", "0"] | ["extern0"] => true, _ => false } }); if fine { names.get_or_insert(w); } fine });
        if ok && close && names.is_none() { o.closes.insert(n.to_string()); } else if ok && !close && let Some(w) = names { o.opens.insert(n.to_string(), w); } }
    o
}
/// The bracket that closes the one at `i`; strings and characters are stepped over.
fn closing(b: &[u8], mut i: usize) -> Option<usize> {
    let mut d = 0; while i < b.len() { match b[i] { b'(' => d += 1, b')' => { d -= 1; if d == 0 { return Some(i) } } b'{' if d < 2 => return None, c @ (b'"' | b'\'') => { i += 1; while i < b.len() && b[i] != c { i += if b[i] == b'\\' { 2 } else { 1 } } } _ => {} } i += 1 } None
}
/// Is `name` a parameter of a template around this node? Then only the caller knows the type.
fn parameter(mut n: Node, name: &str, t: &str) -> bool {
    while let Some(p) = n.parent() { if p.kind() == "template_declaration" && fld(p, "parameters").is_some_and(|l| kids(l).iter().any(|k| t[k.byte_range()].split('=').next().unwrap_or("").split_whitespace().last() == Some(name))) { return true } n = p } false
}
/// Blanks out what `noise` found, and the export macro in `class API Name {`. Also returned: the namespaces the macros opened.
pub fn hide(t: &str, z: &Noise) -> (String, Vec<(usize, usize, String)>) {
    let b = t.as_bytes(); let word = |c: u8| c.is_ascii_alphanumeric() || c == b'_'; let (mut i, mut start, mut gone, mut open, mut spaces) = (0, true, vec![], vec![], vec![]);
    let end = |mut i: usize| { while i < b.len() && word(b[i]) { i += 1 } i }; let skip = |mut i: usize| { while i < b.len() && b[i].is_ascii_whitespace() { i += 1 } i };
    while i < b.len() { let c = b[i]; match c {
        b'\n' => { start = true; i += 1; continue } c if c.is_ascii_whitespace() => { i += 1; continue }
        b'#' if start => { while i < b.len() && b[i] != b'\n' { if b[i] == b'\\' && b.get(i + 1) == Some(&b'\r') { i += 1 } if b[i] == b'/' && b.get(i + 1) == Some(&b'*') { break } i += if b[i] == b'\\' || b[i] == b'\r' && i > 0 && b[i - 1] == b'\\' { 2 } else { 1 } } continue }
        b'/' if b.get(i + 1) == Some(&b'/') => { while i < b.len() && b[i] != b'\n' { i += 1 } continue }
        b'/' if b.get(i + 1) == Some(&b'*') => { i = t.get(i + 2..).and_then(|x| x.find("*/")).map_or(b.len(), |x| i + x + 4); continue }
        b'"' | b'\'' if c == b'"' || i == 0 || !b[i - 1].is_ascii_hexdigit() => { i += 1; while i < b.len() && b[i] != c && b[i] != b'\n' { i += if b[i] == b'\\' { 2 } else { 1 } } i += 1 }
        c if c.is_ascii_alphabetic() || c == b'_' => { let e = end(i); let w = &t[i..e];
            if z.tags.contains(w) && b.get(skip(e)) == Some(&b'(') && let Some(y) = closing(b, skip(e)) { gone.push((i, y + 1)); i = y + 1; start = false; continue }
            if z.nothing.contains(w) { gone.push((i, e)) } else if let Some(n) = z.opens.get(w) { gone.push((i, e)); open.push((e, n)) } else if z.closes.contains(w) { gone.push((i, e)); if let Some((a, n)) = open.pop() { spaces.extend(n.iter().map(|n| (a, i, n.clone()))) } }
            else if matches!(w, "class" | "struct") { let x = skip(e); let y = end(x); let m = skip(y); let n = end(m); let after = skip(n); let caps = &t.as_bytes()[x..y];
                if y > x + 1 && n > m && !b[m].is_ascii_digit() && caps.iter().all(|c| c.is_ascii_uppercase() || c.is_ascii_digit() || *c == b'_') && (after >= b.len() || matches!(b[after], b'{' | b':' | b'<') || b[after..].starts_with(b"final")) && b.get(after + 1) != Some(&b':') { gone.push((x, y)); i = y; start = false; continue } }
            // `TEST(name, "text", 3) {` at the start of a line is a function made by a macro: one plain parameter keeps the parser on course
            if (i == 0 || b[i - 1] == b'\n') && e - i > 1 && !w.contains(|c: char| c.is_lowercase()) && b.get(skip(e)) == Some(&b'(') && let Some(z) = closing(b, skip(e)) && b.get(skip(z + 1)) == Some(&b'{') {
                let a = skip(e) + 1; if t[a..z].contains(|c: char| !c.is_alphanumeric() && !c.is_whitespace() && c != '_' && c != ',') { let from = skip(a); let (x, y) = if word(b[from]) && !b[from].is_ascii_digit() { (end(from), z) } else { (a, z) }; gone.push((x, y)); i = z; start = false; continue } }
            // `CHECK(for (...) f())`: a statement as argument; without the macro around it the parser can read it
            let x = skip(e); if b.get(x) == Some(&b'(') && !w.contains(|c: char| c.is_lowercase()) { let y = skip(x + 1); if (matches!(&t[y..end(y)], "for" | "while" | "do" | "if" | "try" | "switch" | "return") || b[i - i.min(1)].is_ascii_whitespace() && { let m = end(y); let v = skip(m); m > y && v > m && matches!(b.get(skip(end(v))), Some(b'(' | b'=')) && end(v) > v }) && let Some(z) = closing(b, x) { gone.push((i, x + 1)); gone.push((z, z + 1)) } }
            i = e }
        c if c.is_ascii_digit() => i = end(i), _ => i += 1 } start = false }
    if gone.is_empty() { return (t.into(), vec![]) } gone.sort(); gone.dedup(); spaces.sort_by_key(|s| s.0); let mut o = String::with_capacity(t.len()); let mut at = 0; for (a, e) in gone { o += &t[at..a]; let a = if z.fixed.contains(&t[a..e]) && e - a >= 6 { o += "static"; a + 6 } else { a }; o.extend(t.as_bytes()[a..e].iter().map(|c| if matches!(c, b'\n' | b'\r') { *c as char } else { ' ' })); at = e } o += &t[at..]; (o, spaces)
}
/// The text the parser gets, positions unchanged. An `#if` whose branches are not whole statements (`if (a) #else if (b)
/// #endif {`) breaks the parser: its directives become blanks and only the first branch stays. Also returned: the line
/// ranges of the branches taken out, whose calls are then found by their look.
pub fn prepare(t: &str) -> (String, Vec<(usize, usize)>) { let t = &no_data(t);
    if !t.contains("#") { return (t.into(), vec![]) }
    let l: Vec<&str> = t.split_inclusive('\n').collect(); let mut inside = false; let code: Vec<String> = l.iter().map(|x| bare(x, &mut inside)).collect();
    // directives with the lines they continue on
    let mut kind = vec![' '; l.len()]; let mut i = 0;
    while i < l.len() { if let Some(d) = code[i].strip_prefix('#') { let d = d.trim_start(); kind[i] = if d.starts_with("if") { 'i' } else if d.starts_with("el") { 'e' } else if d.starts_with("endif") { 'n' } else { 'o' }; while l[i].trim_end().ends_with('\\') && i + 1 < l.len() { i += 1; kind[i] = '+' } } i += 1 }
    let mut gone = vec![false; l.len()]; let mut out = vec![];
    let mut open: Vec<(Vec<usize>, i32, char)> = vec![]; let (mut depth, mut last) = (0i32, ';'); let mut groups = vec![];
    for i in 0..l.len() { match kind[i] {
        'i' => open.push((vec![i], depth, last)), 'e' => if let Some(g) = open.last_mut() { g.0.push(i); depth = g.1; last = g.2 }, 'n' => if let Some(mut g) = open.pop() { g.0.push(i); groups.push(g) },
        ' ' => { for c in code[i].chars() { match c { '(' => depth += 1, ')' => depth = (depth - 1).max(0), _ => {} } if !c.is_whitespace() { last = c } } } _ => {} } }
    for (at, depth, before) in groups {
        let cpp = code[at[0]].contains("__cplusplus"); let part = |k: usize| (at[k] + 1..at[k + 1]).filter(|i| kind[*i] == ' ').map(|i| code[i].as_str()).filter(|x| !x.is_empty());
        if cpp && (0..at.len() - 1).all(|k| part(k).all(|x| matches!(x.split_whitespace().collect::<String>().as_str(), "}" | "{" | "extern0{" | "extern0"))) { for g in &mut gone[at[0]..=at[at.len() - 1]] { *g = true } continue }
        let whole = |k: usize| { let (mut b, mut p, mut low, mut end, mut first) = (0, 0, 0, ';', String::new()); for x in part(k) { if first.is_empty() { first = x.into() } for c in x.chars() { match c { '{' => b += 1, '}' => b -= 1, '(' => p += 1, ')' => p -= 1, _ => {} } low = low.min(b).min(p); if !c.is_whitespace() { end = c } } } b == 0 && p == 0 && low == 0 && matches!(end, ';' | '}' | ',' | ':' | ')') && !(first.starts_with("else") && !first[4..].starts_with(|c: char| c.is_alphanumeric() || c == '_')) && !(end == ')' && part(k).any(|x| ["if", "for", "while"].iter().any(|w| x.strip_prefix(w).is_some_and(|r| r.trim_start().starts_with('('))))) };
        let all = (0..at.len() - 1).all(whole); if all && depth == 0 && matches!(before, ';' | '{' | '}' | ':' | ')') { continue }
        for &i in &at { let mut k = i; loop { gone[k] = true; k += 1; if k >= l.len() || kind[k] != '+' { break } } }
        let keep = usize::from(at.len() > 2 && code[at[0]].trim_start_matches(['#', ' ']).trim_start_matches("if").trim() == "0");
        if at.len() == 2 || all && before != '(' && (0..at.len() - 1).all(|k| part(k).last().is_none_or(|x| x.ends_with([',', ';', '}']))) { continue }
        for k in 0..at.len() - 1 { if k != keep { for g in &mut gone[at[k]..at[k + 1]] { *g = true } out.push((at[k] + 1, at[k + 1])) } }
    }
    let mut o = String::with_capacity(t.len()); for (x, g) in l.iter().zip(&gone) { if *g { blank(&mut o, x) } else { o += x } } (o, out)
}

#[derive(Default)]
struct Class { bases: Vec<String>, fields: HashMap<String, Option<String>>, declared: HashSet<String> }
/// `takes`: the least and the most arguments.
struct Info { takes: (usize, usize), class: Option<String>, hidden: bool, weak: bool, ret: Option<String>, mac: bool, fixture: Option<String> }
#[derive(Clone)]
struct Macro { file: usize, line: usize, name: String, body: String, at: usize, takes: Option<Vec<String>> }
/// A name that a macro calls only once its arguments are known: passed to it, or built with ##.
#[derive(Clone)]
struct Found { name: String, member: bool, built: bool }
/// Names and types of the parameters and variables of one function.
type Locals = HashMap<String, Option<String>>;
struct At<'x> { file: usize, from: Option<usize>, class: Option<&'x str>, locals: &'x Locals }
enum Pick { To(Vec<usize>), Open, Outside }

pub struct C<'a> { reach: Vec<std::cell::OnceCell<HashSet<usize>>>, inc: Vec<Vec<usize>>, src: &'a [Source], base: usize, out: Graph, info: Vec<Info>, by_name: HashMap<String, Vec<usize>>, classes: HashMap<String, Class>, globals: Locals, own: HashMap<(usize, String), Option<String>>, alias: HashMap<String, String>, by_node: HashMap<(usize, usize), usize>, macros: Vec<Macro>, docs: HashMap<String, String>, least: HashMap<(String, String, usize), usize>, using: HashMap<usize, Vec<String>> }

const PLAIN: [&str; 14] = ["char", "bool", "int", "short", "long", "float", "double", "unsigned", "size_t", "uint8_t", "int8_t", "uint16_t", "uint32_t", "int32_t"];
const KEYWORDS: [&str; 16] = ["if", "for", "while", "switch", "return", "sizeof", "defined", "else", "do", "case", "alignof", "decltype", "typeof", "__typeof__", "__attribute__", "asm"];
/// Objects every Arduino program has: a call on them is never one of the project's own methods.
const KNOWN: [&str; 9] = ["Wire", "Wire1", "SPI", "WiFi", "EEPROM", "SD", "ESP", "Update", "std"];

/// Methods of the standard library's strings, streams, containers, pointers and locks. On an object of unknown type such a name
/// says nothing, even if only one class of the project has it.
const COMMON: [&str; 62] = ["c_str", "str", "data", "size", "length", "empty", "clear", "begin", "end", "cbegin", "cend", "rbegin", "rend", "front", "back", "at", "find", "count", "contains", "insert", "emplace", "emplace_back", "push_back", "pop_back", "push", "pop", "top", "erase", "append", "assign", "substr", "compare", "resize", "reserve", "capacity", "swap", "get", "reset", "release", "lock", "unlock", "try_lock", "wait", "notify_one", "notify_all", "join", "detach", "load", "store", "exchange", "open", "close", "is_open", "read", "write", "flush", "good", "fail", "eof", "what", "has_value", "value"];

/// The name inside a declarator, and whether it declares a function (not a pointer to one).
fn declared(mut n: Node) -> Option<(Node, bool)> {
    let mut func = false;
    loop { match n.kind() {
        "qualified_identifier" => { let mut x = n; while x.kind() == "qualified_identifier" { let Some(y) = fld(x, "name") else { break }; x = y } return Some((n, func || x.kind() == "operator_cast")) }
        "identifier" | "field_identifier" | "type_identifier" | "destructor_name" | "operator_name" | "template_function" => return Some((n, func)),
        "operator_cast" => return Some((n, true)),
        "function_declarator" => { n = fld(n, "declarator")?; func = n.kind() != "parenthesized_declarator" }
        k if k.ends_with("declarator") => { n = fld(n, "declarator").or_else(|| kids(n).into_iter().rev().find(|k| k.kind().ends_with("declarator") || k.kind().ends_with("identifier")))?; }
        _ => return None } }
}
/// The comment right above a node, without its stars and slashes.
fn comment(n: Node, t: &str) -> String {
    let mut v = vec![]; let mut top = n.start_position().row; let mut p = n.prev_sibling();
    while let Some(c) = p { if c.kind() != "comment" || c.end_position().row + 1 < top || c.prev_sibling().is_some_and(|b| b.kind() != "comment" && b.end_position().row == c.start_position().row && b.end_position().column > 0) { break } top = c.start_position().row; v.push(c); p = c.prev_sibling(); }
    v.reverse(); let mut o = vec![];
    for c in v { for l in t[c.byte_range()].lines() { let l = l.trim().trim_start_matches(['/', '*', '!', '<']).trim_end_matches(['/', '*']).trim(); let l = l.strip_prefix("@brief").or(l.strip_prefix("\\brief")).unwrap_or(l).trim(); if l.chars().any(|c| c.is_alphanumeric()) { o.push(l) } } }
    o.join("\n")
}
/// Identifiers in the body of a macro: (name, lines below the start, what comes before, what comes after).
fn tokens(b: &str) -> Vec<(&str, usize, &str, &str)> {
    let c = b.as_bytes(); let (mut v, mut i, mut line) = (vec![], 0, 0);
    while i < c.len() { match c[i] {
        b'\n' => { line += 1; i += 1 }
        b'"' | b'\'' => { let q = c[i]; i += 1; while i < c.len() && c[i] != q { if c[i] == b'\\' { i += 1; if c.get(i) == Some(&b'\n') { line += 1 } } i += 1 } i += 1 }
        b'/' if c.get(i + 1) == Some(&b'*') => { let e = b[i + 2..].find("*/").map_or(c.len(), |x| i + x + 4); line += b[i..e].matches('\n').count(); i = e }
        b'/' if c.get(i + 1) == Some(&b'/') => break,
        x if x.is_ascii_alphabetic() || x == b'_' => { let s = i; while i < c.len() && (c[i].is_ascii_alphanumeric() || c[i] == b'_') { i += 1 } v.push((&b[s..i], line, b[..s].trim_end_matches([' ', '\t', '\\', '\n', '\r']), b[i..].trim_start_matches([' ', '\t', '\\', '\n', '\r']))) }
        x if x.is_ascii_digit() => while i < c.len() && (c[i].is_ascii_alphanumeric() || c[i] == b'_' || c[i] == b'.') { i += 1 },
        _ => i += 1 } } v
}

/// Is the name in front of this text called: `(…)` or `<…>(…)`?
fn called(after: &str) -> bool { if after.starts_with('(') { return true } if !after.starts_with('<') { return false } let mut d = 0; for (i, c) in after.char_indices().take(200) { match c { '<' => d += 1, '>' => { d -= 1; if d == 0 { return after[i + 1..].trim_start().starts_with('(') } } ';' | '{' | '&' | '|' | '"' => return false, _ => {} } } false }
/// `bool name(…) {` in a macro: it makes a function of that name, it does not call one.
fn makes_function(before: &str, after: &str) -> bool {
    let w = before.rsplit(|c: char| !(c.is_alphanumeric() || c == '_')).next().unwrap_or(""); if !(before.ends_with(['&', '*', '>']) || !w.is_empty() && !matches!(w, "else" | "return" | "do" | "new" | "case" | "throw")) { return false }
    let (mut d, mut end) = (0, 0); for (i, c) in after.char_indices() { match c { '(' => d += 1, ')' => { d -= 1; if d == 0 { end = i + 1; break } } _ => {} } } if end == 0 { return false }
    let mut rest = after[end..].trim_start_matches([' ', '\t', '\\', '\n', '\r']); while let Some(x) = ["const", "override", "noexcept", "final"].iter().find_map(|w| rest.strip_prefix(w)) { rest = x.trim_start_matches([' ', '\t', '\\', '\n', '\r']) } rest.starts_with('{')
}
/// `(a, f(b, c)) …` -> a; f(b, c). None: the bracket does not close.
fn arguments(s: &str) -> Option<Vec<String>> {
    let s = s.trim_start(); if !s.starts_with('(') { return None } let b = s.as_bytes(); let (mut v, mut d, mut from, mut i) = (vec![], 0, 1, 0);
    while i < b.len() { match b[i] { q @ (b'"' | b'\'') => { i += 1; while i < b.len() && b[i] != q { if b[i] == b'\\' { i += 1 } i += 1 } } b'(' | b'[' | b'{' => d += 1, b')' | b']' | b'}' => { d -= 1; if d == 0 { v.push(s[from..i].trim().to_string()); return Some(v) } } b',' if d == 1 => { v.push(s[from..i].trim().to_string()); from = i + 1 } _ => {} } i += 1 } None
}
/// `(a, b) …` -> the length of the bracket.
fn closes(s: &str) -> Option<usize> { let mut d = 0; if !s.starts_with('(') { return None } for (i, c) in s.char_indices() { match c { '(' => d += 1, ')' => { d -= 1; if d == 0 { return Some(i + 1) } } _ => {} } } None }
/// The body of a macro with its arguments filled in, and what is new in it: (start, end, built with ##).
fn fill(b: &str, value: impl Fn(&str) -> Option<String>) -> (String, Vec<(usize, usize, bool)>) {
    let c = b.as_bytes(); let (mut o, mut new, mut i) = (String::new(), vec![], 0); let mut glue: Option<usize> = None; let mut last = 0; let word = |x: u8| x.is_ascii_alphanumeric() || x == b'_';
    while i < c.len() {
        if c[i] == b'#' && c.get(i + 1) == Some(&b'#') { o.truncate(o.trim_end_matches([' ', '\t', '\\', '\n', '\r']).len()); i += 2; while i < c.len() && matches!(c[i], b' ' | b'\t' | b'\\' | b'\n' | b'\r') { i += 1 } glue = Some(glue.unwrap_or(last).min(o.len())); if i < c.len() && !word(c[i]) { glue = None } continue }
        if c[i] == b'"' || c[i] == b'\'' { let q = c[i]; let s = i; i += 1; while i < c.len() && c[i] != q { if c[i] == b'\\' { i += 1 } i += 1 } i = (i + 1).min(c.len()); while !b.is_char_boundary(i) { i += 1 } o += &b[s..i]; glue = None; continue }
        if !word(c[i]) { let s = i; i += 1; while !b.is_char_boundary(i) { i += 1 } o += &b[s..i]; glue = None; continue }
        let s = i; while i < c.len() && word(c[i]) { i += 1 } let n = &b[s..i]; let text = b[..s].trim_end().ends_with('#') && !b[..s].trim_end().ends_with("##");
        let at = o.len(); if let Some(v) = value(n) { if text { o.push('0') } else { o += &v; new.push((at, o.len(), false)) } } else { o += n }
        if let Some(g) = glue { new.push((g, o.len(), true)) } last = glue.unwrap_or(at); if !b[i..].trim_start_matches([' ', '\t', '\\', '\n', '\r']).starts_with("##") { glue = None } }
    (o, new)
}
/// What the parser has to read: everything but long runs of blank lines (`no_data` makes them), which cost it as much as code does.
pub fn worth_reading(t: &str) -> Vec<tree_sitter::Range> {
    let mut v = vec![]; let (mut at, mut from, mut blank) = (0, (0, 0), None); let p = |r| tree_sitter::Point::new(r, 0); let range = |a: (usize, usize), b: (usize, usize)| tree_sitter::Range { start_byte: a.0, end_byte: b.0, start_point: p(a.1), end_point: p(b.1) };
    for (r, l) in t.split_inclusive('\n').enumerate() { if l.trim().is_empty() { blank.get_or_insert((at, r)); } else if let Some(b) = blank.take() && at - b.0 > 2000 { if b.0 > from.0 { v.push(range(from, b)) } from = (at, r) } at += l.len() }
    if v.is_empty() && from.0 == 0 { return v } v.push(tree_sitter::Range { start_byte: from.0, end_byte: usize::MAX, start_point: p(from.1), end_point: tree_sitter::Point::new(usize::MAX, usize::MAX) }); v
}
/// The files each file includes: found by the end of the path, the nearest one if there are several.
fn includes(src: &[Source]) -> Vec<Vec<usize>> {
    let mut by: HashMap<&str, Vec<usize>> = HashMap::new(); for (i, s) in src.iter().enumerate().filter(|x| x.1.lang == Lang::C) { by.entry(s.path.rsplit('/').next().unwrap_or("")).or_default().push(i) }
    src.iter().map(|s| { if s.lang != Lang::C { return vec![] } s.text.lines().filter_map(|l| { let p = l.trim_start().strip_prefix('#')?.trim_start().strip_prefix("include")?.trim_start().get(1..)?; let p = &p[..p.find(['"', '>'])?]; let p = p.trim_start_matches("../").trim_start_matches("./");
        by.get(p.rsplit('/').next()?)?.iter().copied().filter(|i| src[*i].path == p || src[*i].path.ends_with(&format!("/{p}"))).max_by_key(|i| src[*i].path.split('/').zip(s.path.split('/')).take_while(|(a, b)| a == b).count()) }).collect() }).collect()
}

impl<'a> C<'a> {
    pub fn new(src: &'a [Source], base: usize) -> Self { C { reach: src.iter().map(|_| Default::default()).collect(), inc: includes(src), src, base, out: Graph::default(), info: vec![], by_name: HashMap::new(), classes: HashMap::new(), globals: HashMap::new(), own: HashMap::new(), alias: HashMap::new(), by_node: HashMap::new(), macros: vec![], docs: HashMap::new(), least: HashMap::new(), using: HashMap::new() } }
    /// Namespaces around a node: those a macro opened, then the written ones.
    fn around(&self, f: usize, n: Node, ns: &[String]) -> Vec<String> { self.src[f].spaces.iter().filter(|s| s.0 <= n.start_byte() && n.start_byte() < s.1).map(|s| s.2.clone()).chain(ns.iter().cloned()).collect() }
    fn text(&self, f: usize, n: Node) -> &'a str { &self.src[f].text[n.byte_range()] }
    fn saw(&mut self, f: usize, n: Node, s: &str) { self.out.seen.insert((f, row(n), s.to_string())); }

    pub fn run(mut self) -> Graph {
        let src = self.src; let files: Vec<(usize, Node<'a>)> = src.iter().enumerate().filter(|x| x.1.lang == Lang::C).filter_map(|(i, s)| Some((i, s.tree.as_ref()?.root_node()))).collect();
        for (f, r) in &files { if r.has_error() { self.out.broken.push(*f) } self.collect(*r, *f, &mut vec![], None); }
        self.named_macros(); for i in 0..self.info.len() { let k = (self.info[i].class.clone().unwrap_or_default(), self.out.funcs[i].name.clone(), self.info[i].takes.1); if let Some(a) = self.least.get(&k) { self.info[i].takes.0 = self.info[i].takes.0.min(*a) } }
        for i in 0..self.out.funcs.len() { if self.out.funcs[i].doc.is_empty() && let Some(d) = self.docs.get(&self.out.funcs[i].qual) { self.out.funcs[i].doc = d.clone() }
            // the virtual function this one overrides
            if let Some(c) = &self.info[i].class { let n = self.out.funcs[i].name.clone(); if n != *c && !n.starts_with('~') { let up: Vec<usize> = self.classes.get(c).map(|k| k.bases.clone()).unwrap_or_default().iter().flat_map(|b| self.method(b, &n)).collect(); self.out.funcs[i].of = up.first().map(|x| x + self.base) } } }
        self.macro_bodies(); for (f, _) in &files { self.taken_out(*f) }
        let none = Locals::new(); for (f, r) in &files { self.walk(*r, &At { file: *f, from: None, class: None, locals: &none }); }
        self.macro_uses(&files.iter().map(|x| x.0).collect::<Vec<_>>()); self.out
    }

    fn collect(&mut self, n: Node<'a>, f: usize, ns: &mut Vec<String>, class: Option<&str>) {
        for k in kids(n) { match k.kind() {
            "function_definition" => { self.function(k, f, ns, class); if let Some(b) = fld(k, "body") { self.collect(b, f, ns, None) } }
            "namespace_definition" => { let s = fld(k, "name").map(|x| self.text(f, x).to_string()); let new = s.is_some(); ns.extend(s); if let Some(b) = fld(k, "body") { self.collect(b, f, ns, None) } if new { ns.pop(); } }
            "class_specifier" | "struct_specifier" | "union_specifier" | "enum_specifier" => self.class(k, k, f, ns, None),
            "type_definition" => {
                let names: Vec<String> = { let mut c = k.walk(); k.children_by_field_name("declarator", &mut c).filter_map(|d| declared(d).filter(|x| !x.1).map(|x| self.text(f, x.0).to_string())).collect() };
                if let Some(t) = fld(k, "type") { if fld(t, "body").is_some() { self.class(t, k, f, ns, names.first().cloned()); } if let Some(o) = self.type_name(t, f) { for a in names { if a != o { self.alias.insert(a, o.clone()); } } } }
            }
            "alias_declaration" => if let (Some(a), Some(t)) = (fld(k, "name"), fld(k, "type").and_then(|t| self.type_name(fld(t, "type").unwrap_or(t), f))) { self.alias.insert(self.text(f, a).into(), t); },
            "field_declaration" | "declaration" => self.declaration(k, f, ns, class),
            "using_declaration" => { let s = self.text(f, k).trim_start_matches("using").trim_end_matches(';').trim(); let s = s.strip_prefix("namespace ").unwrap_or(s).trim().trim_start_matches("::"); self.using.entry(f).or_default().push(s.into()) }
            "preproc_def" | "preproc_function_def" => {
                let (Some(a), b) = (fld(k, "name"), fld(k, "value")) else { continue }; let name = self.text(f, a).to_string(); self.saw(f, a, &name);
                let body = b.map_or("", |b| self.text(f, b)).to_string(); let line = b.map_or(row(k), row); let call = k.kind() == "preproc_function_def";
                if call { let i = self.add(k, k, f, name.clone(), name.clone(), squeeze(self.text(f, k), 160), Info { takes: (0, 99), class: None, hidden: false, weak: false, ret: None, mac: true, fixture: None }); let takes = fld(k, "parameters").map(|p| self.text(f, p).trim_matches(['(', ')']).split(',').map(|x| x.replace(['\\', '\n', '\r'], " ").trim().to_string()).collect()); self.macros.push(Macro { file: f, line, name, body, at: i, takes }); }
                else if body.contains(|c: char| c.is_ascii_alphabetic()) { self.macros.push(Macro { file: f, line, name, body, at: usize::MAX, takes: None }); self.by_node.insert((f, usize::MAX - self.macros.len()), k.start_byte()); }
            }
            _ => self.collect(k, f, ns, class) } }
    }
    fn add(&mut self, n: Node, whole: Node, f: usize, name: String, qual: String, sig: String, info: Info) -> usize {
        let i = self.out.funcs.len(); let t = &self.src[f].text; let mut end = whole.end_position().row + 1; if whole.end_position().column == 0 && end > 1 { end -= 1 }
        self.out.funcs.push(Func { file: f, line: row(n), start: row(whole), end, doc: comment(whole, t), bytes: (whole.start_byte(), whole.end_byte()), method: info.class.is_some(), name: name.clone(), qual, sig, ..Default::default() });
        self.by_name.entry(name).or_default().push(i); self.info.push(info); i
    }
    /// (scopes in front of the name, the name)
    fn split(&self, mut n: Node, f: usize) -> (Vec<String>, String) {
        let mut v = vec![]; while n.kind() == "qualified_identifier" { if let Some(s) = fld(n, "scope") { v.push(self.text(f, s).split('<').next().unwrap_or("").to_string()) } let Some(x) = fld(n, "name") else { break }; n = x }
        if n.kind() == "operator_cast" { return (v, self.text(f, n).split('(').next().unwrap_or("").trim().into()) }
        if matches!(n.kind(), "template_function" | "template_method") && let Some(x) = fld(n, "name") { n = x } (v, self.text(f, n).split_whitespace().collect::<Vec<_>>().join(" "))
    }
    fn function(&mut self, k: Node<'a>, f: usize, ns: &[String], class: Option<&str>) {
        let Some((n, true)) = fld(k, "declarator").and_then(declared) else { return }; let (scope, mut name) = self.split(n, f); if KEYWORDS.contains(&name.as_str()) { return }
        // `TEST(parser, empty) { }`: a macro makes the function, so what stands in brackets is part of its name
        let mut fixture = None;
        if fld(k, "type").is_none() && class.is_none() && scope.is_empty() && name.len() > 1 && !name.contains(|c: char| c.is_lowercase()) && let Some(p) = fld(k, "declarator").and_then(|mut d| { while let Some(x) = fld(d, "declarator").filter(|x| x.kind() == "function_declarator") { d = x } fld(d, "parameters") }) { self.saw(f, n, &name);
            // `TEST_F(BloomTest, Small) { }`: the body is a method of a class derived from BloomTest. TEST(x, y) only names a group
            if name != "TEST" { fixture = self.text(f, p)[1..].split(|c: char| !c.is_alphanumeric() && c != '_' && c != ':').find(|x| !x.is_empty()).map(|x| x.rsplit(':').next().unwrap_or(x).to_string()) }
            name = format!("{name}{}", squeeze(self.text(f, p), 80)); }
        let body = fld(k, "body"); if body.is_none() && kids(k).iter().any(|x| matches!(x.kind(), "default_method_clause" | "delete_method_clause")) { return }
        let last = n.end_position().row + 1; for r in row(n)..=last { self.out.seen.insert((f, r, name.clone())); }
        let head = &self.src[f].text[k.start_byte()..body.map_or(k.end_byte(), |b| b.start_byte())]; let word = |w: &str| head[..n.start_byte() - k.start_byte()].split(|c: char| !c.is_alphanumeric() && c != '_').any(|x| x == w);
        // `X::f` belongs to class X, or to a namespace: a class if a capital or a known one says so later; both are found by name
        let mut q: Vec<String> = self.around(f, k, ns); if let Some(c) = class { q.push(c.into()) } q.extend(scope.iter().cloned()); q.push(name.clone());
        let owner = class.map(String::from).or(scope.last().cloned()); let ret = fld(k, "type").and_then(|t| self.type_name(t, f));
        let info = Info { takes: self.takes(k, f, class.or(owner.as_deref())), hidden: owner.is_none() && word("static") || head.contains("_INLINE") && owner.is_none(), weak: word("__weak") || word("weak") || word("WEAK") || head.contains("weak"), class: owner, ret, mac: false, fixture };
        let sig = squeeze(head, 200); let i = self.add(n, k, f, name.clone(), q.join("::"), sig, info); self.by_node.insert((f, k.start_byte()), i);
        let x = &mut self.out.funcs[i]; x.note = if x.method { "" } else if matches!(name.as_str(), "main" | "app_main" | "setup" | "loop") { "the startup code or framework calls it" } else if name.ends_with("_IRQHandler") || matches!(name.as_str(), "Reset_Handler" | "NMI_Handler" | "HardFault_Handler" | "MemManage_Handler" | "BusFault_Handler" | "UsageFault_Handler" | "SVC_Handler" | "DebugMon_Handler" | "PendSV_Handler" | "SysTick_Handler") { "an interrupt handler: the processor calls it through the vector table" } else { "" }.into();
    }
    /// How many arguments a function takes. Defaults stand at the declaration in the class, so they are kept from there.
    fn takes(&self, k: Node, f: usize, class: Option<&str>) -> (usize, usize) {
        let mut n = fld(k, "declarator"); while let Some(x) = n { if x.kind() == "function_declarator" { break } n = fld(x, "declarator").or_else(|| kids(x).into_iter().find(|k| k.kind().ends_with("declarator"))); }
        let Some((n, p)) = n.and_then(|n| Some((n, fld(n, "parameters")?))) else { return (0, 99) }; let v = kids(p); let all: Vec<_> = v.iter().filter(|x| x.kind().contains("parameter")).collect();
        let max = if self.text(f, p).contains("...") { 99 } else if all.len() == 1 && self.text(f, *all[0]) == "void" { 0 } else { all.len() }; let min = all.iter().filter(|x| x.kind() == "parameter_declaration").count().min(max);
        let name = declared(n).map(|x| self.split(x.0, f).1).unwrap_or_default(); let least = self.least.get(&(class.unwrap_or("").to_string(), name, max)).copied().unwrap_or(min); (min.min(least), max)
    }
    fn class(&mut self, k: Node<'a>, whole: Node<'a>, f: usize, ns: &mut Vec<String>, alias: Option<String>) {
        let Some(body) = fld(k, "body") else { return }; let Some(name) = fld(k, "name").map(|x| self.split(x, f).1).or(alias.clone()) else { return self.collect(body, f, ns, None) };
        let shown = alias.unwrap_or(name.clone()); let mut q = self.around(f, k, ns); q.push(shown.clone()); let head = &self.src[f].text[whole.start_byte()..body.start_byte()];
        self.out.types.push(Func { file: f, line: row(k), start: row(whole), end: whole.end_position().row + 1, name: shown.clone(), qual: q.join("::"), sig: format!("{} {}", squeeze(head, 120), if head.contains(&shown) { "" } else { &shown }).trim().into(), doc: comment(whole, &self.src[f].text), bytes: (whole.start_byte(), whole.end_byte()), ..Default::default() });
        if k.kind() == "enum_specifier" { return }
        let bases: Vec<String> = kids(k).into_iter().filter(|x| x.kind() == "base_class_clause").flat_map(kids).filter_map(|b| self.type_name(b, f)).collect();
        let c = self.classes.entry(name.clone()).or_default(); for b in bases { if !c.bases.contains(&b) { c.bases.push(b) } }
        self.collect(body, f, ns, Some(&name));
    }
    /// Prototypes, class members and global variables.
    fn declaration(&mut self, k: Node<'a>, f: usize, ns: &mut Vec<String>, class: Option<&str>) {
        let ty = fld(k, "type"); if let Some(t) = ty && fld(t, "body").is_some() { self.class(t, k, f, ns, None) } let ty = ty.and_then(|t| self.type_name(t, f));
        let d: Vec<Node> = { let mut c = k.walk(); k.children_by_field_name("declarator", &mut c).collect() };
        for d in d { let Some((n, func)) = declared(d) else { continue }; let (_, name) = self.split(n, f);
            if func {
                self.saw(f, n, &name); { let mut x = d; while x.kind() != "function_declarator" { let Some(y) = fld(x, "declarator").or_else(|| kids(x).into_iter().find(|k| k.kind().ends_with("declarator"))) else { break }; x = y } let (a, b) = self.takes(k, f, class); if a < b { self.least.insert((class.unwrap_or("").into(), name.clone(), b), a); } } let q = self.around(f, k, ns).into_iter().chain(class.map(String::from)).chain([name.clone()]).collect::<Vec<_>>().join("::"); let doc = comment(k, &self.src[f].text); if !doc.is_empty() { self.docs.entry(q.clone()).or_insert(doc); }
                if let Some(c) = class { self.classes.entry(c.into()).or_default().declared.insert(name.clone());
                    // a pure virtual function has no body anywhere, but calls go to it
                    if fld(k, "default_value").is_some_and(|v| self.text(f, v) == "0") { let sig = squeeze(self.text(f, k), 200); self.add(n, k, f, name, q, sig, Info { takes: self.takes(k, f, class), class: Some(c.into()), hidden: false, weak: false, ret: ty.clone(), mac: false, fixture: None }); } }
            } else if let Some(c) = class { self.classes.entry(c.into()).or_default().fields.insert(name, ty.clone()); }
            else { self.own.insert((f, name.clone()), ty.clone()); let e = self.globals.entry(name).or_insert(ty.clone()); if *e != ty { *e = None } } }
    }
    /// The class a type names. Smart pointers stand for what they point to, "[]X" is a container of X.
    fn type_name(&self, n: Node, f: usize) -> Option<String> {
        match n.kind() {
            "type_identifier" | "identifier" | "primitive_type" | "sized_type_specifier" | "namespace_identifier" => Some(self.text(f, n).into()),
            "qualified_identifier" => self.type_name(fld(n, "name")?, f), "type_descriptor" => self.type_name(fld(n, "type")?, f),
            "struct_specifier" | "class_specifier" | "union_specifier" | "enum_specifier" => self.type_name(fld(n, "name")?, f),
            "template_type" => { let a = self.text(f, fld(n, "name")?); let inner = || kids(fld(n, "arguments")?).first().and_then(|x| self.type_name(*x, f));
                match a { "unique_ptr" | "shared_ptr" | "optional" => inner(), "vector" | "array" | "list" | "deque" | "span" | "set" => inner().map(|x| format!("[]{x}")), _ => Some(a.into()) } }
            _ => None }
    }
    fn real(&self, t: &str) -> String { let mut t = t.to_string(); for _ in 0..8 { if self.classes.contains_key(&t) { break } match self.alias.get(&t) { Some(a) => t = a.clone(), None => break } } t }

    /// `#define LOG my_log`: a macro without arguments counts too when it names a function.
    fn named_macros(&mut self) {
        for _ in 0..4 { let mut new = false;
            for m in 0..self.macros.len() { if self.macros[m].at != usize::MAX { continue } let x = &self.macros[m]; if !tokens(&x.body).iter().any(|t| t.0 != x.name && self.by_name.contains_key(t.0)) { continue }
                let (f, start) = (x.file, self.by_node[&(x.file, usize::MAX - (m + 1))]); let name = x.name.clone(); let Some(n) = self.src[f].tree.as_ref().and_then(|t| t.root_node().descendant_for_byte_range(start, start + 1)).and_then(|mut n| { while n.kind() != "preproc_def" { n = n.parent()? } Some(n) }) else { continue };
                let sig = squeeze(&self.src[f].text[n.byte_range()], 160); self.macros[m].at = self.add(n, n, f, name.clone(), name, sig, Info { takes: (0, 99), class: None, hidden: false, weak: false, ret: None, mac: true, fixture: None }); new = true }
            if !new { break } }
    }
    fn macro_bodies(&mut self) {
        for m in self.macros.clone() {
            let from = (m.at != usize::MAX).then_some(m.at);
            for (n, l, before, after) in tokens(&m.body) {
                let line = m.line + l;
                if after.starts_with("##") || before.ends_with("##") { let (a, b) = if after.starts_with("##") { (n, "") } else { ("", n) }; if n.len() > 2 && !self.is_parameter(from, n) { self.out.paste.push((m.file, line, a.into(), b.into())) } continue }
                let call = after.starts_with('('); if call { self.out.seen.insert((m.file, line, n.to_string())); }
                if (before.ends_with('.') || before.ends_with("->")) && call { let all: Vec<usize> = self.by_name.get(n).into_iter().flatten().copied().filter(|i| self.info[*i].class.is_some()).collect();
                    if !COMMON.contains(&n) && all.iter().all(|i| self.info[*i].class == self.info[all[0]].class) { for t in all { self.link(t, m.file, line, from, true, true) } } else { self.out.open.push(Open { from: from.map(|x| x + self.base), file: m.file, name: n.into(), line }) } continue }
                if n == m.name || call && makes_function(before, after) || before.ends_with('.') || before.ends_with("->") || self.is_parameter(from, n) { continue }
                match self.free(n, m.file) { Pick::To(v) => for t in v { self.link(t, m.file, line, from, call || m.body.trim() == n, false) }, Pick::Open => self.out.open.push(Open { from: from.map(|x| x + self.base), file: m.file, name: n.into(), line }), Pick::Outside if call && !KEYWORDS.contains(&n) => self.out.outside.push(Open { from: from.map(|x| x + self.base), file: m.file, name: n.into(), line }), _ => {} } } }
    }
    /// Every use of a macro in the code, found by its name: whatever the parser made of it, a macro's name is a use of the macro.
    /// The arguments then show the calls that the macro alone does not: a function passed to it, a name built with ##.
    fn macro_uses(&mut self, files: &[usize]) {
        let by: HashMap<String, Vec<usize>> = { let mut m: HashMap<String, Vec<usize>> = HashMap::new(); for (i, x) in self.macros.iter().enumerate() { if x.at != usize::MAX { m.entry(x.name.clone()).or_default().push(i) } } m }; if by.is_empty() { return }
        // worth a closer look: macros that build names or call what they are given, and those that use such a macro
        let mut deep: Vec<bool> = self.macros.iter().map(|m| m.takes.as_ref().is_some_and(|p| tokens(&m.body).iter().any(|t| t.2.ends_with("##") || t.3.starts_with("##") || p.iter().any(|x| x == t.0) && called(t.3)))).collect();
        loop { let new: Vec<usize> = (0..deep.len()).filter(|i| !deep[*i] && tokens(&self.macros[*i].body).iter().any(|t| by.get(t.0).is_some_and(|v| v.iter().any(|k| deep[*k])))).collect(); if new.is_empty() { break } for i in new { deep[i] = true } }
        let mut had: HashSet<(usize, usize, usize)> = self.out.edges.iter().filter(|e| e.call).map(|e| (e.file, e.line, e.to)).collect(); let mut memo = HashMap::new(); let mut open: HashSet<(usize, usize, String)> = HashSet::new(); let mut done = HashSet::new(); let mut missed: Vec<usize> = vec![];
        for o in &self.out.open { if by.contains_key(&o.name) { open.insert((o.file, o.line, o.name.clone())); } }
        for f in files.iter().copied() {
            let src = self.src; let mut inside = false; let mut code: Vec<String> = src[f].text.lines().map(|l| bare(l, &mut inside)).collect(); let mut goes = false;
            for l in &mut code { let hash = goes || l.starts_with('#'); goes = hash && l.ends_with('\\'); if hash { l.clear() } }
            let own: Vec<usize> = (0..self.out.funcs.len()).filter(|i| self.out.funcs[*i].file == f && !self.info[*i].mac).collect(); let broken = self.out.broken.contains(&f); let mut depth: Vec<bool> = vec![];
            for r in 0..code.len() { let top = depth.iter().all(|x| *x);
                for (n, _, before, after) in tokens(&code[r]) { let Some(v) = by.get(n) else { continue }; let line = r + 1; let v: Vec<usize> = v.iter().copied().filter(|k| self.macros[*k].takes.is_none() || after.starts_with('(') || after.is_empty() && code.get(r + 1).is_some_and(|x| x.starts_with('('))).collect(); if v.is_empty() || before.ends_with("->") || before.ends_with('.') { continue }
                    let Pick::To(to) = self.free(n, f) else { continue }; if !to.iter().all(|i| self.info[*i].mac) { continue } let v: Vec<usize> = v.into_iter().filter(|k| to.contains(&self.macros[*k].at)).collect(); if v.is_empty() { continue }
                    let from = own.iter().copied().filter(|i| { let x = &self.out.funcs[*i]; x.start <= line && line <= x.end }).max_by_key(|i| self.out.funcs[*i].start);
                    // outside every function, in a file that the parser did not get: believe it only if the braces agree
                    if from.is_none() && broken && !(top && before.is_empty() && src[f].text.lines().nth(r).is_some_and(|l| l.starts_with(n))) { missed.extend(&v); continue }
                    self.out.seen.insert((f, line, n.into())); done.insert((f, line, n.to_string())); for k in &v { let t = self.macros[*k].at; if from != Some(t) && had.insert((f, line, t + self.base)) { self.link(t, f, line, from, true, false) } }
                    if from.is_none() { for (l, n) in self.chain(after, &code, f, r, &mut had) { let k = (f, l, n); open.insert(k.clone()); done.insert(k); } }
                    if !v.iter().any(|k| deep[*k]) { continue }
                    let mut rest = after.to_string(); for l in code.iter().skip(r + 1).take(60) { if arguments(&rest).is_some() { break } rest.push('\n'); rest += l; }
                    for k in v { let a = arguments(&rest).unwrap_or_default(); let found = self.expand(k, &a, &by, &deep, &mut memo, &mut vec![]); let class = from.and_then(|i| self.info[i].class.clone());
                        for x in found { self.found(&x, f, line, from, class.as_deref(), &mut had) } } }
                // a namespace does not count as a block
                for (i, c) in code[r].char_indices() { match c { '{' => { let l = code[r][..i].trim(); let l = if l.is_empty() && r > 0 { code[r - 1].as_str() } else { l }; depth.push(l.starts_with("namespace") || l.starts_with("inline namespace") || l.starts_with("extern 0")) } '}' => { depth.pop(); } _ => {} } } } }
        self.out.open.retain(|o| !(open.contains(&(o.file, o.line, o.name.clone())) && done.contains(&(o.file, o.line, o.name.clone()))));
        // a function given to a macro that calls it is called there, not only mentioned
        let calls: HashSet<(usize, usize, usize)> = self.out.edges.iter().filter(|e| e.call).map(|e| (e.file, e.line, e.to)).collect(); self.out.edges.retain(|e| e.call || !calls.contains(&(e.file, e.line, e.to)));
        // names built with ## are known now, unless a macro is used in a place that could not be read, or nowhere
        let mut todo = missed; let mut bad: HashSet<usize> = HashSet::new(); while let Some(m) = todo.pop() { if bad.insert(m) { for t in tokens(&self.macros[m].body) { todo.extend(by.get(t.0).into_iter().flatten()) } } }
        let known: HashSet<(usize, usize)> = memo.keys().map(|k: &(usize, Vec<String>)| k.0).filter(|m| !bad.contains(m)).flat_map(|m| { let m = &self.macros[m]; (0..=m.body.matches('\n').count()).map(move |l| (m.file, m.line + l)) }).collect(); self.out.paste.retain(|p| !known.contains(&(p.0, p.1)));
    }
    /// `BENCHMARK(x)->Arg(1)->Arg(2);` outside every function: the calls on what the macro leaves behind.
    fn chain(&mut self, after: &str, code: &[String], f: usize, r: usize, had: &mut HashSet<(usize, usize, usize)>) -> Vec<(usize, String)> {
        let mut linked = vec![]; let mut t = after.to_string(); for l in code.iter().skip(r + 1).take(60) { if t.contains(';') { break } t.push('\n'); t += l; } let mut at = 0;
        loop { let Some(n) = closes(&t[at..]) else { return linked }; at += n; let gap = t[at..].len() - t[at..].trim_start().len(); at += gap; let Some(x) = t[at..].strip_prefix("->").or(t[at..].strip_prefix('.')) else { return linked }; let x = x.trim_start(); let n: String = x.chars().take_while(|c| c.is_alphanumeric() || *c == '_').collect(); if n.is_empty() || !x[n.len()..].starts_with('(') { return linked }
            at = t.len() - x.len(); let line = r + 1 + t[..at].matches('\n').count(); at += n.len(); self.out.seen.insert((f, line, n.clone())); self.found(&Found { name: n.clone(), member: true, built: false }, f, line, None, None, had);
            if self.by_name.get(&n).into_iter().flatten().any(|i| had.contains(&(f, line, i + self.base))) { linked.push((line, n)) } }
    }
    /// The calls of macro `m` with these arguments that depend on them.
    fn expand(&self, m: usize, args: &[String], by: &HashMap<String, Vec<usize>>, deep: &[bool], memo: &mut HashMap<(usize, Vec<String>), Vec<Found>>, up: &mut Vec<usize>) -> Vec<Found> {
        if !deep[m] || up.contains(&m) || up.len() > 7 { return vec![] } let key = (m, args.to_vec()); if let Some(v) = memo.get(&key) { return v.clone() }
        let x = &self.macros[m]; let p = x.takes.clone().unwrap_or_default(); let value = |n: &str| -> Option<String> { if n == "__VA_ARGS__" { return Some(args.get(p.len().saturating_sub(1)..).unwrap_or(&[]).join(", ")) } p.iter().position(|q| q == n).map(|i| args.get(i).cloned().unwrap_or_default()) };
        let (text, mut new) = fill(&x.body, value); new.sort_by_key(|r| !r.2); let mut v: Vec<Found> = vec![]; up.push(m); if text.len() < 20000 {
            for (n, _, before, after) in tokens(&text) { let at = n.as_ptr() as usize - text.as_ptr() as usize; let fresh = new.iter().find(|r| r.0 <= at && at + n.len() <= r.1).filter(|r| r.2 || r.1 == at + n.len() && text[r.0..at].chars().all(|c| c.is_alphanumeric() || matches!(c, '_' | ':' | '&' | ' ')));
                if let Some(k) = by.get(n) { if let Some(r) = fresh { v.push(Found { name: n.into(), member: false, built: r.2 }) } let a = arguments(after); for k in k { if let (Some(a), true) = (&a, self.macros[*k].takes.is_some()) { v.extend(self.expand(*k, a, by, deep, memo, up)) } } continue }
                if let Some(r) = fresh && called(after) && !KEYWORDS.contains(&n) { let q = text[..at].rsplit(|c: char| !(c.is_alphanumeric() || c == '_' || c == ':')).next().unwrap_or(""); v.push(Found { name: format!("{q}{n}"), member: before.ends_with('.') || before.ends_with("->"), built: r.2 }) } } }
        up.pop(); let mut once = HashSet::new(); v.retain(|x| once.insert((x.name.clone(), x.member))); if up.is_empty() || v.is_empty() || up.len() < 6 { memo.insert(key, v.clone()); } v
    }
    fn found(&mut self, x: &Found, file: usize, line: usize, from: Option<usize>, class: Option<&str>, had: &mut HashSet<(usize, usize, usize)>) {
        let (scope, n) = x.name.rsplit_once("::").unwrap_or(("", &x.name)); let methods: Vec<usize> = self.by_name.get(n).into_iter().flatten().copied().filter(|i| self.is_method(*i)).collect(); let one = !methods.is_empty() && !COMMON.contains(&n) && methods.iter().all(|i| self.info[*i].class == self.info[methods[0]].class);
        let open = Open { from: from.map(|x| x + self.base), file, name: n.into(), line };
        let (v, guess) = if x.member { if one { (methods, true) } else { if !methods.is_empty() { self.out.open.push(open) } return } }
            else if !scope.is_empty() { let last = scope.rsplit("::").next().unwrap_or(""); let v = self.method(last, n); (if v.is_empty() { let end = format!("{last}::{n}"); self.by_name.get(n).into_iter().flatten().copied().filter(|i| { let q = &self.out.funcs[*i].qual; *q == end || q.ends_with(&format!("::{end}")) }).collect() } else { v }, false) }
            else { let v = class.map(|c| self.method(c, n)).unwrap_or_default(); if !v.is_empty() { (v, false) } else { match self.free(n, file) { Pick::To(v) => (v, false), Pick::Open => { self.out.open.push(open); return } Pick::Outside if x.built && one => (methods, true), _ => return } } };
        for t in v { if from != Some(t) && had.insert((file, line, t + self.base)) { self.link(t, file, line, from, true, guess) } }
    }
    /// Calls in `#if` branches that the parser did not get.
    fn taken_out(&mut self, f: usize) {
        let src = self.src; let gone = src[f].cut.clone(); if gone.is_empty() { return } let l: Vec<&str> = src[f].text.lines().collect(); let mut inside = false; let code: Vec<String> = l.iter().map(|x| bare(x, &mut inside)).collect();
        for (a, b) in gone { for r in a..=b.min(l.len()) { if code[r - 1].starts_with('#') { continue }
            let Some(i) = (0..self.out.funcs.len()).filter(|i| { let x = &self.out.funcs[*i]; x.file == f && x.start < r && r <= x.end && !self.info[*i].mac }).max_by_key(|i| self.out.funcs[*i].start) else { continue };
            for (n, _, before, after) in tokens(&code[r - 1]) { if n == self.out.funcs[i].name || KEYWORDS.contains(&n) || !after.starts_with('(') { continue } let open = Open { from: Some(i + self.base), file: f, name: n.into(), line: r };
                if before.ends_with(['.', '>']) { if self.by_name.get(n).is_some_and(|v| v.iter().any(|i| self.info[*i].class.is_some())) { self.out.open.push(open) } continue }
                self.out.seen.insert((f, r, n.into())); match self.free(n, f) { Pick::To(v) => for t in v { self.link(t, f, r, Some(i), true, false) }, Pick::Open => self.out.open.push(open), Pick::Outside => self.out.outside.push(open) } } } }
    }
    fn is_parameter(&self, m: Option<usize>, n: &str) -> bool { m.is_some_and(|m| { let f = &self.out.funcs[m]; f.sig[f.sig.find(&f.name).map_or(0, |x| x + f.name.len())..].strip_prefix('(').and_then(|r| r.split(')').next()).is_some_and(|p| p.split(',').any(|x| x.trim() == n)) }) }

    fn link(&mut self, to: usize, file: usize, line: usize, from: Option<usize>, call: bool, guess: bool) { self.out.edges.push(Edge { from: from.map(|x| x + self.base), file, to: to + self.base, line, call, guess, off: false }) }
    /// Which of several functions with one name does this file mean? C has no imports to ask: its own file first, then
    /// what lies nearest in the folders. Several programs side by side in one folder stay apart this way.
    fn pick(&self, v: Vec<usize>, file: usize) -> Pick {
        let own: Vec<usize> = v.iter().copied().filter(|i| self.out.funcs[*i].file == file).collect(); if !own.is_empty() { return Pick::To(own) }
        let path = |f: usize| self.src[f].path.as_str(); let header = |f: usize| path(f).rsplit('.').next().is_some_and(|e| HEADERS.contains(&e));
        let bound = |i: &usize| self.info[*i].hidden || self.info[*i].mac; let seen = self.reach(file);
        // a macro or a static function of a header is meant only where that header is included
        let known = v.iter().any(|i| bound(i) && seen.contains(&self.out.funcs[*i].file));
        let v: Vec<usize> = v.into_iter().filter(|i| { let f = self.out.funcs[*i].file; !bound(i) || seen.contains(&f) || header(f) && !known }).collect(); if v.is_empty() { return Pick::Outside }
        if known { return Pick::To(v.into_iter().filter(|i| bound(i)).collect()) }
        let near = |i: &usize| path(self.out.funcs[*i].file).split('/').zip(path(file).split('/')).take_while(|(a, b)| a == b).count(); let best = v.iter().map(near).max().unwrap();
        let v: Vec<usize> = v.into_iter().filter(|i| near(i) == best).collect(); let one = v.iter().all(|i| self.out.funcs[*i].file == self.out.funcs[v[0]].file);
        if one || v.iter().any(|i| self.info[*i].weak) { Pick::To(v) } else { Pick::Open }
    }
    /// Every file that `f` includes, directly or not.
    fn reach(&self, f: usize) -> &HashSet<usize> { self.reach[f].get_or_init(|| { let mut s = HashSet::new(); let mut todo = self.inc[f].clone(); while let Some(x) = todo.pop() { if s.insert(x) { todo.extend(&self.inc[x]) } } s }) }
    /// A plain name that is not a method.
    fn free(&self, n: &str, file: usize) -> Pick { let v: Vec<usize> = self.by_name.get(n).into_iter().flatten().copied().filter(|i| !self.is_method(*i)).collect(); if v.is_empty() { Pick::Outside } else { self.pick(v, file) } }
    /// The same, seen from one place: of functions with one name in several namespaces, those the place can name without `ns::`.
    fn free_at(&self, n: &str, a: &At) -> Pick {
        let v: Vec<usize> = self.by_name.get(n).into_iter().flatten().copied().filter(|i| !self.is_method(*i)).collect(); if v.is_empty() { return Pick::Outside }
        let space = |i: usize| { let f = &self.out.funcs[i]; f.qual[..f.qual.len().saturating_sub(f.name.len())].trim_end_matches("::") }; let Some(from) = a.from else { return self.pick(v, a.file) };
        if v.iter().all(|i| space(*i) == space(v[0])) { return self.pick(v, a.file) }
        let here = space(from); let around = |s: &str| s.is_empty() || here == s || here.strip_prefix(s).is_some_and(|r| r.starts_with("::"));
        let ends = |full: &str, u: &str| full == u || full.strip_suffix(u).is_some_and(|r| r.ends_with("::")); let seen = self.reach(a.file);
        let used = |i: usize| self.using.iter().any(|(f, u)| (*f == a.file || seen.contains(f)) && u.iter().any(|u| !space(i).is_empty() && ends(space(i), u) || ends(&self.out.funcs[i].qual, u)));
        let best = v.iter().filter(|i| around(space(**i))).map(|i| space(*i).len()).max(); let see: Vec<usize> = v.iter().copied().filter(|i| around(space(*i)) && Some(space(*i).len()) == best || used(*i)).collect();
        self.pick(if see.is_empty() { v } else { see }, a.file)
    }
    /// `a::f`: a method of class a, or a function of namespace a.
    fn qualified(&self, f: Node, a: &At) -> Vec<usize> {
        let (s, n) = self.split(f, a.file); if s.first().is_some_and(|x| x == "std") { return vec![] } let last = s.last().cloned().unwrap_or_default();
        if last.is_empty() { return if let Pick::To(v) = self.free(&n, a.file) { v } else { vec![] } } let v = self.method(&last, &n); if !v.is_empty() { return v }
        let end = format!("{last}::{n}"); self.by_name.get(&n).into_iter().flatten().copied().filter(|i| { let q = &self.out.funcs[*i].qual; *q == end || q.ends_with(&format!("::{end}")) }).collect()
    }
    /// `ns::f` looks like a method until no class of that name is known.
    fn is_method(&self, i: usize) -> bool { self.info[i].class.as_ref().is_some_and(|c| self.classes.contains_key(c)) }
    fn method(&self, c: &str, n: &str) -> Vec<usize> {
        let mut todo = vec![self.real(c)]; let mut seen = HashSet::new();
        while !todo.is_empty() { let mut up = vec![]; for c in todo { if !seen.insert(c.clone()) { continue } let v: Vec<usize> = self.by_name.get(n).into_iter().flatten().copied().filter(|i| self.info[*i].class.as_deref() == Some(&c)).collect(); if !v.is_empty() { return v } if let Some(k) = self.classes.get(&c) { up.extend(k.bases.iter().map(|b| self.real(b))) } } todo = up } vec![]
    }
    /// `f()` in a class inside another class: the function of the class around it.
    fn outer(&self, a: &At, n: &str) -> Vec<usize> { let Some(i) = a.from else { return vec![] }; let q: Vec<&str> = self.out.funcs[i].qual.split("::").collect(); q.iter().rev().skip(2).filter(|c| self.classes.contains_key(**c)).map(|c| self.method(c, n)).find(|v| !v.is_empty()).unwrap_or_default() }
    fn declares(&self, c: &str, n: &str) -> bool { let c = self.real(c); self.classes.get(&c).is_some_and(|k| k.declared.contains(n) || k.bases.iter().any(|b| *b != c && self.declares(b, n))) }
    fn field(&self, c: &str, n: &str, depth: usize) -> Option<Option<String>> { if depth > 8 { return None } let k = self.classes.get(&self.real(c))?; k.fields.get(n).cloned().or_else(|| k.bases.iter().find_map(|b| self.field(b, n, depth + 1))) }

    /// The class of an expression; None = unknown.
    fn ty(&self, n: Node, a: &At) -> Option<String> {
        match n.kind() {
            "this" => a.class.map(String::from),
            "identifier" => { let s = self.text(a.file, n); if let Some(t) = a.locals.get(s) { return t.clone() } if let Some(t) = a.class.and_then(|c| self.field(c, s, 0)) { return t } self.global(a.file, s) }
            "field_expression" => self.field(&self.ty(fld(n, "argument")?, a)?, self.text(a.file, fld(n, "field")?), 0).flatten(),
            "qualified_identifier" => { let (s, x) = self.split(n, a.file); self.field(s.last()?, &x, 0).flatten() }
            // an element that is a plain number has no members: then the name was a pointer, and `p[i]` is one of its objects
            "subscript_expression" => { let t = self.ty(fld(n, "argument")?, a)?; if let Some(x) = t.strip_prefix("[]") { return Some(x.into()) } if !self.classes.contains_key(&self.real(&t)) { return None } if let Some(i) = self.method(&t, "operator[]").first() { let r = self.info[*i].ret.clone()?; if self.classes.contains_key(&self.real(&r)) { return Some(r) } return PLAIN.contains(&r.as_str()).then_some(t) } (!self.declares(&t, "operator[]")).then_some(t) }
            "pointer_expression" | "parenthesized_expression" => self.ty(fld(n, "argument").or_else(|| kids(n).into_iter().next())?, a),
            "new_expression" | "cast_expression" | "compound_literal_expression" => self.type_name(fld(n, "type")?, a.file),
            "call_expression" => { let f = fld(n, "function")?;
                if matches!(f.kind(), "identifier" | "type_identifier") && self.classes.contains_key(&self.real(self.text(a.file, f))) { return Some(self.text(a.file, f).into()) }
                if f.kind() == "template_function" && self.text(a.file, f).contains("_cast<") { return kids(fld(f, "arguments")?).first().and_then(|x| self.type_name(*x, a.file)) }
                let v = self.targets(f, a); let r = self.info[*v.first()?].ret.clone()?; v.iter().all(|i| self.info[*i].ret.as_ref() == Some(&r)).then_some(r) }
            "conditional_expression" => fld(n, "consequence").and_then(|x| self.ty(x, a)).or_else(|| fld(n, "alternative").and_then(|x| self.ty(x, a))),
            _ => None }
    }
    /// A global variable: of this file, of what it includes, or of any file if they all agree.
    fn global(&self, f: usize, s: &str) -> Option<String> { let own = |f: usize| self.own.get(&(f, s.to_string())); if let Some(t) = own(f) { return t.clone() } if let Some(t) = self.globals.get(s)? { return Some(t.clone()) } self.reach(f).iter().find_map(|x| own(*x)).cloned().flatten() }
    /// Overloads: keep those that take as many arguments as the call gives, if there are any.
    fn arity(&self, v: Vec<usize>, call: Node) -> Vec<usize> {
        let mut call = call; if call.kind() == "type_identifier" || call.kind() == "qualified_identifier" || call.kind() == "identifier" || call.kind() == "field_expression" || call.kind() == "template_function" { let Some(p) = call.parent() else { return v }; call = p }
        let given = match call.kind() { "call_expression" | "new_expression" | "field_initializer" => fld(call, "arguments").or_else(|| kids(call).into_iter().find(|k| k.kind() == "argument_list")).map_or(0, |a| kids(a).iter().filter(|k| k.kind() != "comment").count()),
            "declaration" => { let Some(d) = fld(call, "declarator") else { return v }; if d.kind() != "init_declarator" { 0 } else if let Some(x) = fld(d, "value").filter(|x| x.kind() == "argument_list") { kids(x).len() } else { return v } } _ => return v };
        if v.len() < 2 { return v } let fit: Vec<usize> = v.iter().copied().filter(|i| { let (a, b) = self.info[*i].takes; a <= given && given <= b }).collect(); if fit.is_empty() { v } else { fit }
    }
    fn targets(&self, f: Node, a: &At) -> Vec<usize> {
        match f.kind() {
            "identifier" | "template_function" => { let n = self.split(f, a.file).1; if let Some(c) = a.class { let v = self.method(c, &n); if !v.is_empty() { return v } } if let Pick::To(v) = self.free_at(&n, a) { v } else { vec![] } }
            "field_expression" => fld(f, "argument").and_then(|x| self.ty(x, a)).zip(fld(f, "field")).map(|(t, n)| self.method(&t, &self.split(n, a.file).1)).unwrap_or_default(),
            "qualified_identifier" => self.qualified(f, a),
            _ => vec![] }
    }
    fn locals(&self, n: Node<'a>, a: &At, o: &mut Locals) {
        for k in kids(n) { if matches!(k.kind(), "parameter_declaration" | "optional_parameter_declaration" | "declaration" | "for_range_loop" | "condition_clause") {
                let ty = fld(k, "type"); let auto = ty.is_some_and(|t| t.kind() == "placeholder_type_specifier"); let named = ty.and_then(|t| self.type_name(t, a.file));
                let d: Vec<Node> = { let mut c = k.walk(); k.children_by_field_name("declarator", &mut c).collect() };
                for d in d { let Some((x, func)) = declared(d) else { continue }; if func && !named.as_ref().is_some_and(|t| self.classes.contains_key(&self.real(t))) { continue }
                    let t = if auto { let b = At { file: a.file, from: a.from, class: a.class, locals: o }; if k.kind() == "for_range_loop" { fld(k, "right").and_then(|r| self.ty(r, &b)).and_then(|t| t.strip_prefix("[]").map(String::from)) } else { fld(d, "value").and_then(|v| self.ty(v, &b)) } } else { named.clone() };
                    let s = self.text(a.file, x).to_string(); if let Some(old) = o.get_mut(&s) { if *old != t { *old = None } } else { o.insert(s, t); } } }
            self.locals(k, a, o) }
    }

    fn walk(&mut self, n: Node<'a>, a: &At) {
        match n.kind() {
            "function_definition" => if let Some(i) = self.by_node.get(&(a.file, n.start_byte())).copied() {
                let class = self.info[i].class.clone().or_else(|| self.info[i].fixture.as_ref().map(|c| self.real(c)).filter(|c| self.classes.contains_key(c))); let mut l = Locals::new();
                // `TEST(name) { }`: the function is made by the macro TEST, and runs what is in it
                if let Some((m, _)) = self.out.funcs[i].name.clone().split_once('(') { for t in self.by_name.get(m).cloned().unwrap_or_default() { if self.info[t].mac { self.link(t, a.file, row(n), Some(i), true, false) } } } let b = At { file: a.file, from: Some(i), class: class.as_deref(), locals: a.locals }; self.locals(n, &b, &mut l);
                let b = At { locals: &l, ..b }; for k in kids(n) { self.walk(k, &b) } return },
            "call_expression" => { if let Some(f) = fld(n, "function") { self.call(f, a); if f.kind() == "field_expression" { if let Some(x) = fld(f, "argument") { self.walk(x, a) } } else if !matches!(f.kind(), "identifier" | "qualified_identifier") { self.walk(f, a) } } if let Some(x) = fld(n, "arguments") { self.walk(x, a) } return }
            "new_expression" => if let Some(t) = fld(n, "type") { self.construct(t, t, a) },
            "field_initializer" => { let k = kids(n); if let Some(x) = k.first() { let s = self.split(*x, a.file).1; let t = a.class.and_then(|c| self.field(c, &s, 0)).flatten().unwrap_or(s); for i in self.arity(self.method(&t, &t), n) { self.link(i, a.file, row(*x), a.from, true, false) } } for x in k.into_iter().skip(1) { self.walk(x, a) } return }
            "declaration" => if let Some(t) = fld(n, "type") { let mut c = n.walk(); if n.children_by_field_name("declarator", &mut c).any(|d| { let d = if d.kind() == "init_declarator" { fld(d, "declarator").unwrap_or(d) } else { d }; d.kind() == "identifier" || (d.kind() == "function_declarator" && a.from.is_some()) }) && !self.text(a.file, n).starts_with("extern") { self.construct(t, t, a) } },
            "identifier" | "qualified_identifier" => { self.mention(n, a); return }
            "preproc_def" | "preproc_function_def" | "comment" | "string_literal" => return,
            "function_declarator" => { for k in kids(n).into_iter().skip(1) { self.walk(k, a) } return }
            _ => {} }
        for k in kids(n) { self.walk(k, a) }
    }
    fn construct(&mut self, t: Node, at: Node, a: &At) { if let Some(c) = self.type_name(t, a.file) { let c = self.real(&c); for i in self.arity(self.method(&c, &c), t) { if self.info[i].class.as_deref() == Some(&c) { self.link(i, a.file, row(at), a.from, true, false) } } } }
    /// A function named without calling it: passed on, stored in a table, its address taken.
    fn mention(&mut self, n: Node, a: &At) {
        let (s, name) = self.split(n, a.file); if s.is_empty() && a.locals.contains_key(&name) { return }
        let v = match s.last() { Some(c) => self.method(c, &name), None => match self.free_at(&name, a) { Pick::To(v) => v, _ => return } };
        for i in v { let sig = &self.out.funcs[i].sig; let rest = &sig[sig.find(&name).unwrap_or(0) + name.len()..]; if self.info[i].mac && rest.starts_with('(') { continue } let used = self.info[i].mac && rest.contains('('); self.link(i, a.file, row(n), a.from, used, false) }
    }
    fn call(&mut self, f: Node<'a>, a: &At) {
        let from = a.from.map(|x| x + self.base);
        // C has no calls outside functions: the parser lost its way here
        if from.is_none() && self.out.broken.contains(&a.file) { let (_, name) = self.split(if f.kind() == "field_expression" { fld(f, "field").unwrap_or(f) } else { f }, a.file); if self.by_name.contains_key(&name) { self.out.open.push(Open { from, file: a.file, name, line: row(f) }) } return }
        match f.kind() {
            "identifier" | "template_function" => { let n = self.split(f, a.file).1; self.saw(a.file, f, &n); if KEYWORDS.contains(&n.as_str()) { return }
                // a variable of that name: in another block of the function the name may still be the method
                if a.locals.contains_key(&n) { if a.class.is_some_and(|c| !self.method(c, &n).is_empty()) { self.out.open.push(Open { from, file: a.file, name: n, line: row(f) }) } return }
                if let Some(c) = a.class { let v = self.arity(self.method(c, &n), f); if !v.is_empty() { for i in v { self.link(i, a.file, row(f), a.from, true, false) } return } if self.declares(c, &n) { return }
                    let v = self.arity(self.outer(a, &n), f); if !v.is_empty() { for i in v { self.link(i, a.file, row(f), a.from, true, false) } return } }
                let k = self.real(&n); if self.classes.contains_key(&k) { for i in self.arity(self.method(&k, &k), f) { self.link(i, a.file, row(f), a.from, true, false) } if !self.by_name.contains_key(&n) { return } }
                match self.free_at(&n, a) { Pick::To(v) => for i in self.arity(v, f) { self.link(i, a.file, row(f), a.from, true, false) }, Pick::Open => self.out.open.push(Open { from, file: a.file, name: n, line: row(f) }), Pick::Outside => self.out.outside.push(Open { from, file: a.file, name: n, line: row(f) }) } }
            "qualified_identifier" => { let (s, n) = self.split(f, a.file); self.saw(a.file, f, &n); if s.first().is_some_and(|x| x == "std") { return }
                let last = s.last().cloned().unwrap_or_default(); let v = self.qualified(f, a);
                if v.is_empty() && self.by_name.contains_key(&n) && parameter(f, &last, &self.src[a.file].text) { self.out.open.push(Open { from, file: a.file, name: n, line: row(f) }); return } if v.is_empty() { self.out.outside.push(Open { from, file: a.file, name: n, line: row(f) }) } for i in self.arity(v, f) { self.link(i, a.file, row(f), a.from, true, false) } }
            "field_expression" => { let (Some(x), Some(n)) = (fld(f, "argument"), fld(f, "field")) else { return }; let n = { self.saw(a.file, n, &self.split(n, a.file).1); (self.split(n, a.file).1, row(n)) }; let (n, line) = n;
                let all: Vec<usize> = self.by_name.get(&n).into_iter().flatten().copied().filter(|i| self.info[*i].class.is_some()).collect(); if all.is_empty() { return }
                match self.ty(x, a) {
                    Some(t) => { let mut v = self.method(&t, &n);
                        // an iterator or a pointer class: `it->f()` goes to what its operator-> gives
                        let arrow = v.is_empty() && self.classes.contains_key(&self.real(&t)) && fld(f, "operator").is_some_and(|o| self.text(a.file, o) == "->"); if arrow && let Some(u) = self.method(&t, "operator->").first().and_then(|i| self.info[*i].ret.clone()) { v = self.method(&u, &n) }
                        // the type is not one of the project's (an iterator), or its name also stands for another one
                        let other = v.is_empty() && !COMMON.contains(&n.as_str()) && if self.classes.contains_key(&self.real(&t)) { self.alias.contains_key(&t) } else { t.to_lowercase().contains("iterator") && fld(f, "operator").is_some_and(|o| self.text(a.file, o) == "->") };
                        if v.is_empty() && (arrow || other || parameter(f, &t, &self.src[a.file].text)) { self.out.open.push(Open { from, file: a.file, name: n, line }); return } for i in self.arity(v, f) { self.link(i, a.file, line, a.from, true, false) } }
                    None => { let mut r = x; while let Some(y) = fld(r, "argument").or_else(|| fld(r, "function")) { r = y } let o = self.text(a.file, r).split("::").next().unwrap_or(""); if KNOWN.contains(&o) || o.to_lowercase().contains("serial") { return }
                        let one = !COMMON.contains(&n.as_str()) && all.iter().all(|i| self.info[*i].class == self.info[all[0]].class); if one && self.declared_here(r, a) { for i in self.arity(all, f) { self.link(i, a.file, line, a.from, true, true) } } else { self.out.open.push(Open { from, file: a.file, name: n, line }) } } } }
            _ => {} }
    }
    /// Is the object declared somewhere in the code that was read?
    fn declared_here(&self, n: Node, a: &At) -> bool { let s = self.text(a.file, n); n.kind() == "this" || a.locals.contains_key(s) || self.globals.contains_key(s) || a.class.is_some_and(|c| self.field(c, s, 0).is_some()) }
}
