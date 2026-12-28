//! The commands as MCP tools over stdio. The project is read again only when a file has changed.
use crate::answer::Project;
use serde_json::{Value, json};
use std::io::{BufRead, Write};
use std::path::{Path, PathBuf};

pub fn tools() -> Value {
    let t = |name: &str, about: &str, arg: &str, hint: &str| json!({"name": name, "description": about, "inputSchema": {"type": "object", "properties": {arg: {"type": "string", "description": hint}, "project": {"type": "string", "description": "project folder, full path; default: the folder this session started in"}, "limit": {"type": "integer"}}, "required": [arg]}, "annotations": {"readOnlyHint": true}});
    let n = "parse, Reader::parse or src/reader.rs::parse";
    json!([
        t("search", "Find functions, types and document sections by meaning or keyword (Rust, Python, C, C++, Markdown). Start here when you do not know the name.", "query", "a few words"),
        t("callers", "Who calls a function or C macro. Use before changing it. If several functions have the name, the answer lists their exact names instead: call again with the one you mean. Places under INCOMPLETE are UNVERIFIED: check the code before you count one as a caller. C/C++: with build files (CubeIDE, compile_commands.json) calls outside the Debug build are listed apart; without them every #if branch is read.", "name", n),
        t("callees", "Which functions of this project a function calls.", "name", n),
        t("impact", "Everything that reaches a function through any number of calls, level by level. Use before changing what a widely used function does.", "name", n),
        json!({"name": "path", "description": "One chain of calls from one function to another, with the line of each step.", "inputSchema": {"type": "object", "properties": {"from": {"type": "string", "description": "a name; * stands for any letters: *_IRQHandler asks for every interrupt"}, "to": {"type": "string"}, "project": {"type": "string"}}, "required": ["from", "to"]}, "annotations": {"readOnlyHint": true}}),
        t("show", "Source code of one function or type, with line numbers.", "name", n),
        t("outline", "All functions, types or headings of one file, with line numbers.", "file", "src/reader.rs"),
        json!({"name": "list_files", "description": "The files of the project. Use it to see whether a file or folder, such as tests, exists.", "inputSchema": {"type": "object", "properties": {"folder": {"type": "string"}, "limit": {"type": "integer"}, "project": {"type": "string"}}}}),
    ])
}
fn stamp(root: &Path) -> u64 {
    use std::hash::{Hash, Hasher}; let mut h = std::hash::DefaultHasher::new(); std::fs::read(root.join(".scmtignore")).ok().hash(&mut h);
    for e in ignore::WalkBuilder::new(root).require_git(false).add_custom_ignore_filename(".scmtignore").sort_by_file_path(|a, b| a.cmp(b)).build().flatten() { if let Ok(m) = e.metadata() && m.is_file() { (e.path(), m.len(), m.modified().ok()).hash(&mut h) } } h.finish()
}
/// The folder to read. Reading a whole home folder or disk would take minutes and gigabytes.
fn folder(root: &Path, asked: Option<&str>) -> Result<PathBuf, String> {
    let d = asked.filter(|s| !s.is_empty()).map_or(root.to_path_buf(), |s| root.join(s));
    let Ok(d) = d.canonicalize() else { return Err(format!("There is no folder {}.", d.display())) };
    let home = std::env::var_os("HOME").and_then(|h| Path::new(&h).canonicalize().ok());
    if !d.is_dir() || d.parent().is_none() || home.is_some_and(|h| h.starts_with(&d)) { return Err(format!("{} is not one project. Give the project folder as `project`, for example {{\"project\": \"/home/me/my-project\"}}.", d.display())) }
    Ok(d)
}
const ROOM: usize = 5500; // characters; a longer reply is often cut by the client
/// Every file that is not ignored, code or not. A long list shows the folder's own files and how many each subfolder holds.
pub(crate) fn files(root: &Path, under: &str, limit: usize) -> String {
    let under = under.trim().trim_start_matches("./").trim_end_matches('/'); let under = if under == "." { "" } else { under };
    let mut all: Vec<String> = ignore::WalkBuilder::new(root).require_git(false).add_custom_ignore_filename(".scmtignore").build().flatten()
        .filter(|e| e.file_type().is_some_and(|t| t.is_file())).filter_map(|e| e.path().strip_prefix(root).ok().map(|p| p.to_string_lossy().replace('\\', "/"))).collect();
    all.sort();
    let v: Vec<&str> = all.iter().filter_map(|p| if under.is_empty() { Some(p.as_str()) } else { p.strip_prefix(under)?.strip_prefix('/') }).collect();
    if v.is_empty() { return format!("No files under `{under}`. It does not exist or all of it is ignored.") }
    let at = |p: &str| if under.is_empty() { p.to_string() } else { format!("{under}/{p}") };
    if v.len() <= limit { let o = v.iter().map(|p| at(p)).collect::<Vec<_>>().join("\n"); if o.len() <= ROOM { return o } }
    let mut subs = std::collections::BTreeMap::new(); let mut own = vec![];
    for p in &v { match p.split_once('/') { Some((d, _)) => *subs.entry(d).or_insert(0) += 1, None => own.push(at(p)) } }
    let mut o = format!("{} files. Give one of the folders as `folder` to see its files.\n", v.len());
    for (d, n) in subs { o += &format!("{}/ ({n} files)\n", at(d)); }
    let mut shown = 0; for p in own.iter().take(limit) { if o.len() + p.len() > ROOM { break } o += &format!("{p}\n"); shown += 1; }
    if own.len() > shown { o += &format!("… {} more files here\n", own.len() - shown); }
    o
}
pub fn serve(root: PathBuf) {
    let mut have: Option<(PathBuf, u64, Project)> = None; let out = std::io::stdout();
    for l in std::io::stdin().lock().lines() {
        let Ok(l) = l else { break }; let Ok(r) = serde_json::from_str::<Value>(&l) else { continue }; let Some(id) = r.get("id") else { continue };
        let res = match r["method"].as_str().unwrap_or("") {
            "initialize" => Ok(json!({"protocolVersion": r["params"]["protocolVersion"].as_str().unwrap_or("2024-11-05"), "capabilities": {"tools": {}}, "serverInfo": {"name": "scmt", "version": env!("CARGO_PKG_VERSION")}})),
            "tools/list" => Ok(json!({"tools": tools()})), "ping" => Ok(json!({})),
            "tools/call" => {
                let (n, a) = (r["params"]["name"].as_str().unwrap_or(""), &r["params"]["arguments"]); let arg = ["query", "name", "file"].iter().find_map(|k| a[k].as_str()).unwrap_or(""); let way = match (a["from"].as_str(), a["to"].as_str()) { (Some(a), Some(b)) => format!("{} {}", a.trim(), b.trim()), _ => String::new() }; let arg = if n == "path" { &way } else { arg };
                let limit = a["limit"].as_u64().map(|x| x as usize);
                let known = tools().as_array().unwrap().iter().any(|t| t["name"] == n);
                let (text, bad) = if !known { (format!("There is no tool `{n}`. Tools: search, callers, callees, impact, path, show, outline, list_files."), true) } else if n == "list_files" { match folder(&root, a["project"].as_str()) { Err(e) => (e, true), Ok(dir) => (files(&dir, a["folder"].as_str().unwrap_or(""), limit.unwrap_or(150)), false) } } else if arg.is_empty() { (if n == "path" { "`path` needs `from` and `to`, for example {\"from\": \"main\", \"to\": \"parse\"}.".into() } else { format!("`{n}` needs one text argument, for example {{\"name\": \"parse\"}}.") }, true) } else {
                    match folder(&root, a["project"].as_str()) { Err(e) => (e, true), Ok(dir) => {
                        let s = stamp(&dir); if have.as_ref().is_none_or(|h| h.0 != dir || h.1 != s) { let old = have.take().filter(|h| h.0 == dir).map(|h| h.2); let p = Project::again(old, &dir, false, &crate::answer::choice()); have = Some((dir, s, p)) } (have.as_ref().unwrap().2.ask(n, arg, limit), false) } } };
                Ok(json!({"content": [{"type": "text", "text": text}], "isError": bad}))
            }
            m => Err(json!({"code": -32601, "message": format!("unknown method {m}")})),
        };
        let mut o = out.lock(); let _ = writeln!(o, "{}", match res { Ok(x) => json!({"jsonrpc": "2.0", "id": id, "result": x}), Err(e) => json!({"jsonrpc": "2.0", "id": id, "error": e}) }); let _ = o.flush();
    }
}
