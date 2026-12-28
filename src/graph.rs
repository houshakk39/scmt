//! What every language front end produces.
use tree_sitter::{Node, Tree};

#[derive(Default)]
pub struct Source { pub path: String, pub text: String, pub tree: Option<Tree>, pub lang: Lang,
    /// C: lines the parser did not get, and namespaces opened by a macro (from byte, to byte, name).
    pub cut: Vec<(usize, usize)>, pub spaces: Vec<(usize, usize, String)>,
    /// Rust: which macro stood where (by byte). C: the object-like macros this file defines.
    pub macros: std::collections::HashMap<usize, String>, pub defines: Vec<(String, String)> }
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Default)]
pub enum Lang { Rust, Python, #[default] Doc, C }

#[derive(Default, Debug)]
pub struct Func {
    pub file: usize, pub name: String, pub qual: String, pub line: usize, pub start: usize, pub end: usize,
    pub sig: String, pub doc: String, pub bytes: (usize, usize),
    /// Set when something outside the project calls it on its own, for example an external trait.
    pub note: String,
    /// The trait function this one implements.
    pub of: Option<usize>,
    /// Called as x.name(…).
    pub method: bool,
}
/// `call`: a direct call; otherwise the function is only mentioned (passed on as a value).
/// `off`: the build settings leave it out.
/// `guess`: the receiver type is unknown and the name is unique in the project.
pub struct Edge { pub from: Option<usize>, pub file: usize, pub to: usize, pub line: usize, pub call: bool, pub guess: bool, pub off: bool }
/// A call that may go to a project function of this name, but could not be decided.
pub struct Open { pub from: Option<usize>, pub file: usize, pub name: String, pub line: usize }
/// `seen`: file, line and name of every call that was looked at, whatever came out of it.
/// `outside`: C calls of functions that are not defined in the code that was read. `paste`: macros that build a name
/// with ##, as (file, line, start of the name, end of the name). `skipped`: folders of vendor code left out.
/// `types`: structs, enums, traits and classes, for search and outlines only.
#[derive(Default)]
pub struct Graph { pub types: Vec<Func>, pub funcs: Vec<Func>, pub edges: Vec<Edge>, pub open: Vec<Open>, pub seen: std::collections::HashSet<(usize, usize, String)>, pub broken: Vec<usize>, pub outside: Vec<Open>, pub paste: Vec<(usize, usize, String, String)>, pub skipped: Vec<String>, pub assembly: Vec<String> }

pub fn kids<'a>(n: Node<'a>) -> Vec<Node<'a>> { let mut c = n.walk(); n.named_children(&mut c).collect() }
pub fn fld<'a>(n: Node<'a>, f: &str) -> Option<Node<'a>> { n.child_by_field_name(f) }
pub fn row(n: Node) -> usize { n.start_position().row + 1 }
/// One line, spaces squeezed, at most `max` characters.
pub fn squeeze(s: &str, max: usize) -> String {
    let t = s.split_whitespace().collect::<Vec<_>>().join(" ");
    if t.chars().count() > max { t.chars().take(max.saturating_sub(1)).collect::<String>() + "…" } else { t }
}
