//! Several levels of calls: who reaches a function (`impact`), and one chain between two functions (`path`).
use crate::answer::Project;
use crate::graph::*;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet, VecDeque};

/// How a function was reached: its distance, and the edge that leads one step nearer to the asked one.
struct Step { level: usize, at: (usize, usize), next: usize, may: bool }
/// Stands for a function that is used here but defined in a library or a skipped vendor folder.
const LIBRARY: usize = usize::MAX;
/// A step of a chain: the function, and the line where it calls (or passes on) the next one.
struct Link { f: usize, at: Option<(usize, usize)>, how: &'static str }

impl Project {
    pub fn macro_(&self, i: usize) -> bool { let f = &self.g.funcs[i]; self.src[f.file].lang == Lang::C && f.sig.starts_with('#') }
    fn spot(&self, i: usize) -> String { let f = &self.g.funcs[i]; format!("{}:{} {}{}", self.src[f.file].path, f.line, f.qual, if self.macro_(i) { " (macro)" } else { "" }) }
    fn family(&self) -> HashMap<usize, Vec<usize>> { let mut m: HashMap<usize, Vec<usize>> = HashMap::new(); for (i, f) in self.g.funcs.iter().enumerate() { if let Some(t) = f.of { m.entry(t).or_default().push(i) } } m }
    /// Calls of a function that this project does not define: (caller, file, line).
    fn library(&self, s: &str) -> Vec<(usize, (usize, usize))> { let n = s.trim().trim_end_matches("()"); self.g.outside.iter().filter(|o| o.name == n && self.uses(o.file, o.line) != Some(false)).filter_map(|o| Some((o.from?, (o.file, o.line)))).collect() }
    /// Everything that reaches `v` (or makes the `calls` of a library function), nearest first. A macro is not a level of its own: it takes that of the function that uses it.
    fn above(&self, v: &[usize], calls: &[(usize, (usize, usize))]) -> (Vec<usize>, HashMap<usize, Step>) {
        let mut to: HashMap<usize, Vec<usize>> = HashMap::new(); for (k, e) in self.g.edges.iter().enumerate() { if e.call && !e.off && e.from.is_some() { to.entry(e.to).or_default().push(k) } } let kin = self.family();
        let mut dist: HashMap<usize, Step> = HashMap::new(); let mut done: HashSet<usize> = HashSet::new(); let mut order = vec![]; let mut q: VecDeque<(usize, usize)> = v.iter().map(|i| (*i, 0)).collect();
        for (p, at) in calls { if !dist.contains_key(p) { dist.insert(*p, Step { level: 1, at: *at, next: LIBRARY, may: false }); q.push_back((*p, 1)) } }
        while let Some((x, d)) = q.pop_front() {
            if !done.insert(x) { continue } if !v.contains(&x) { order.push(x) } let n = d + if d > 0 && self.macro_(x) { 0 } else { 1 };
            // a call of the trait function may land in this implementation; a call of an implementation belongs to its trait function
            let same = std::iter::once((x, false)).chain(self.g.funcs[x].of.map(|t| (t, true))).chain(kin.get(&x).into_iter().flatten().map(|k| (*k, false)));
            for (t, may) in same { for k in to.get(&t).into_iter().flatten() { let e = &self.g.edges[*k]; let p = e.from.unwrap(); if done.contains(&p) || dist.get(&p).is_some_and(|s| s.level <= n) { continue }
                dist.insert(p, Step { level: n, at: (e.file, e.line), next: x, may: may || e.guess }); if n == d { q.push_front((p, n)) } else { q.push_back((p, n)) } } } }
        dist.retain(|k, _| !v.contains(k)); (order, dist)
    }
    /// What the list cannot show: (function, places that may call it), (function, where it is passed on), uses in code that was not analysed.
    #[allow(clippy::type_complexity)]
    fn gaps(&self, v: &[usize]) -> (Vec<(usize, usize)>, Vec<(usize, String)>, Vec<(String, String)>, bool) {
        const MOST: usize = 400; let mut names = HashSet::new(); let unsure = v.iter().take(MOST).filter(|i| names.insert((self.g.funcs[**i].name.as_str(), self.g.funcs[**i].method))).map(|i| (*i, self.unsure_all(&[*i]).len())).filter(|x| x.1 > 0).collect();
        let set: HashSet<usize> = v.iter().copied().collect(); let mut seen = HashSet::new();
        let passed = self.g.edges.iter().filter(|e| !e.call && !e.off && set.contains(&e.to) && seen.insert(e.to)).map(|e| (e.to, format!("{}:{}{}", self.src[e.file].path, e.line, e.from.map_or(String::new(), |f| format!(" in {}", self.g.funcs[f].qual))))).collect();
        (unsure, passed, self.beyond_all(v), v.len() > MOST)
    }
    pub fn impact(&self, s: &str, depth: usize, limit: usize) -> String {
        let v = self.find(s); let calls = if v.is_empty() { self.library(s) } else { vec![] }; if v.is_empty() && calls.is_empty() { return self.missing(s) } if v.len() > 6 { return self.several(s, &v) }
        let (order, dist) = self.above(&v, &calls); let real: Vec<usize> = order.iter().copied().filter(|i| !self.macro_(*i)).collect(); let top = real.iter().map(|i| dist[i].level).max().unwrap_or(0);
        let mut o = if v.is_empty() { format!("{s} (not defined in the code that was read: a library, or a skipped vendor folder)") } else { v.iter().map(|i| self.spot(*i)).collect::<Vec<_>>().join("\n") }; let tests = real.iter().filter(|i| crate::answer::is_test(&self.src[self.g.funcs[**i].file].path)).count();
        o += &format!(" — {} function{} reach{} it, over {top} level{}{}\n", real.len(), if real.len() == 1 { "" } else { "s" }, if real.len() == 1 { "es" } else { "" }, if top == 1 { "" } else { "s" }, if tests > 0 { format!(" ({tests} in tests)") } else { String::new() });
        for l in 1..=top.min(depth) { let here: Vec<usize> = order.iter().copied().filter(|i| dist[i].level == l).collect(); o += &format!("level {l}{}\n", if l == 1 { ", the direct callers" } else { "" });
            for i in here.iter().take(limit) { let d = &dist[i]; o += &format!("  {}:{} {}{} → {}{}\n", self.src[d.at.0].path, d.at.1, self.g.funcs[*i].qual, if self.macro_(*i) { " (macro)" } else { "" }, if d.next == LIBRARY { s } else { &self.g.funcs[d.next].qual }, if d.may { " (likely)" } else { "" }); }
            if here.len() > limit { o += &format!("  … {} more, raise limit\n", here.len() - limit) } }
        if top > depth { o += &format!("levels {} to {top}: {} more functions, raise depth\n", depth + 1, real.iter().filter(|i| dist[i].level > depth).count()) }
        let ends: Vec<&str> = { let has: HashSet<usize> = dist.values().map(|s| s.next).collect(); let mut e: Vec<&str> = real.iter().filter(|i| !has.contains(i) && self.incoming(**i, true, false).is_empty()).map(|i| self.g.funcs[*i].name.as_str()).collect(); e.sort(); e.dedup(); e };
        if !ends.is_empty() { o += &format!("Nothing in this project calls these, the chains start there: {}{}\n", ends.iter().take(12).copied().collect::<Vec<_>>().join(", "), if ends.len() > 12 { format!(" and {} more", ends.len() - 12) } else { String::new() }) }
        let all: Vec<usize> = v.iter().chain(&order).copied().collect(); let (unsure, passed, far, cut) = self.gaps(&all);
        if !passed.is_empty() { o += &format!("Passed on as a value (callback, task, table), whoever calls them that way is not in the list:\n{}{}", passed.iter().take(8).map(|(i, w)| format!("  {} at {w}\n", self.g.funcs[*i].qual)).collect::<String>(), if passed.len() > 8 { format!("  … {} more\n", passed.len() - 8) } else { String::new() }) }
        // the startup file is the start of a chain, not a gap in it
        let (start, far): (Vec<_>, Vec<_>) = far.into_iter().partition(|x| x.1.trim_start().split(':').next().is_some_and(|p| p.ends_with(".s") || p.ends_with(".S")));
        if !start.is_empty() { let mut n: Vec<&str> = start.iter().map(|x| x.0.as_str()).collect(); n.dedup(); o += &format!("Used by assembly code (startup, vector table): {}{}, first at{}", n.iter().take(12).copied().collect::<Vec<_>>().join(", "), if n.len() > 12 { ", …" } else { "" }, start[0].1.replacen("  ", " ", 1)) }
        let mut w = String::new();
        if !unsure.is_empty() { w += &format!("INCOMPLETE: more places may call {} of these functions, `callers NAME` lists them: {}{}\n", unsure.len(), unsure.iter().take(10).map(|(i, n)| format!("{} ({n})", self.g.funcs[*i].qual)).collect::<Vec<_>>().join(", "), if unsure.len() > 10 { ", …" } else { "" }) }
        if !far.is_empty() { w += &format!("INCOMPLETE: code that SCMT did not analyse (vendor folders, assembly) uses {} of them in {} place{}:\n{}{}", far.iter().map(|x| &x.0).collect::<HashSet<_>>().len(), far.len(), if far.len() == 1 { "" } else { "s" }, far.iter().take(5).map(|x| x.1.as_str()).collect::<String>(), if far.len() > 5 { format!("  … {} more\n", far.len() - 5) } else { String::new() }) }
        if cut { w += "INCOMPLETE: only the 400 nearest functions were checked for missing callers.\n" } w + &o
    }
    pub fn impact_json(&self, s: &str) -> Value {
        let v = self.find(s); let calls = if v.is_empty() { self.library(s) } else { vec![] }; let (order, dist) = self.above(&v, &calls); let all: Vec<usize> = v.iter().chain(&order).copied().collect(); let (unsure, passed, mut far, cut) = self.gaps(&all); far.retain(|x| !x.1.trim_start().split(':').next().is_some_and(|p| p.ends_with(".s") || p.ends_with(".S")));
        let c: Vec<Value> = order.iter().filter(|i| !self.macro_(**i)).map(|i| { let f = &self.g.funcs[*i]; json!({"file": self.src[f.file].path, "name": f.name, "line": f.line, "level": dist[i].level}) }).collect();
        json!({"reached_by": c, "found": !v.is_empty() || !calls.is_empty(), "warning": v.is_empty() || !unsure.is_empty() || !far.is_empty() || cut, "unsure": unsure.iter().map(|x| &self.g.funcs[x.0].name).collect::<Vec<_>>(), "passed_on": passed.iter().map(|x| &self.g.funcs[x.0].name).collect::<Vec<_>>()})
    }
    /// The shortest chain from `a` to one of `b`. `values`: follow functions that are passed on, too.
    fn chain(&self, out: &HashMap<usize, Vec<usize>>, kin: &HashMap<usize, Vec<usize>>, a: usize, b: &HashSet<usize>, calls: &[(usize, (usize, usize))], values: bool) -> Result<Vec<Link>, HashSet<usize>> {
        let mut from: HashMap<usize, (usize, usize, &'static str)> = HashMap::new(); let mut seen: HashSet<usize> = [a].into(); let mut q: VecDeque<usize> = [a].into();
        let back = |from: &HashMap<usize, (usize, usize, &'static str)>, mut c: Vec<Link>, mut y: usize| { while let Some((p, k, h)) = from.get(&y) { let e = &self.g.edges[*k]; c.push(Link { f: *p, at: Some((e.file, e.line)), how: h }); y = *p } c.reverse(); c };
        while let Some(x) = q.pop_front() {
            if let Some((_, at)) = calls.iter().find(|c| c.0 == x) { return Ok(back(&from, vec![Link { f: LIBRARY, at: None, how: "" }, Link { f: x, at: Some(*at), how: "calls" }], x)) }
            for k in out.get(&x).into_iter().flatten() { let e = &self.g.edges[*k]; if !e.call && !values { continue } let how = if !e.call { "passes on" } else if e.guess { "calls (likely)" } else { "calls" };
                for (t, how) in std::iter::once((e.to, how)).chain(kin.get(&e.to).into_iter().flatten().map(|t| (*t, "calls (through the trait)"))) {
                    if b.contains(&t) { return Ok(back(&from, vec![Link { f: t, at: None, how: "" }, Link { f: x, at: Some((e.file, e.line)), how }], x)) }
                    if seen.insert(t) { from.insert(t, (x, *k, how)); q.push_back(t) } } } }
        Err(seen)
    }
    fn out(&self) -> HashMap<usize, Vec<usize>> { let mut m: HashMap<usize, Vec<usize>> = HashMap::new(); for (k, e) in self.g.edges.iter().enumerate() { if !e.off && let Some(f) = e.from { m.entry(f).or_default().push(k) } } m }
    /// The functions meant by a name; `*` stands for any letters: `*_IRQHandler`.
    fn starts(&self, s: &str) -> Vec<usize> {
        let Some((a, b)) = s.split_once('*') else { return self.find(s) };
        (0..self.g.funcs.len()).filter(|i| { let f = &self.g.funcs[*i]; f.name.len() >= a.len() + b.len() && f.name.starts_with(a) && f.name.ends_with(b) && !self.macro_(*i) && self.uses(f.file, f.line) != Some(false) }).collect()
    }
    fn draw(&self, c: &[Link], b: &str) -> String { c.iter().map(|l| match l.at { Some((f, n)) => format!("  {} {} at {}:{n}\n", self.g.funcs[l.f].qual, l.how, self.src[f].path), None if l.f == LIBRARY => format!("  {b} (a library, or a skipped vendor folder)\n"), None => format!("  {}\n", self.spot(l.f)) }).collect() }
    pub fn path(&self, a: &str, b: &str) -> String {
        if a.is_empty() || b.is_empty() { return "`path` needs two names, for example: path main HAL_Delay. `*` stands for any letters: path '*_IRQHandler' HAL_Delay.".into() }
        let (from, to) = (self.starts(a), self.find(b)); if from.is_empty() { return if a.contains('*') { format!("No function matches `{a}` here.{}", self.skipped()) } else { self.missing(a) } } let calls = if to.is_empty() { self.library(b) } else { vec![] }; if to.is_empty() && calls.is_empty() { return self.missing(b) }
        let (out, kin) = (self.out(), self.family()); let goal: HashSet<usize> = to.iter().copied().collect(); let mut o = String::new(); let (mut direct, mut value, mut none) = (0, 0, 0); let mut reach: HashSet<usize> = HashSet::new();
        for i in &from { match self.chain(&out, &kin, *i, &goal, &calls, false) {
            Ok(c) => { direct += 1; if direct <= 10 { o += &format!("{} step{}:\n{}", c.len() - 1, if c.len() == 2 { "" } else { "s" }, self.draw(&c, b)) } }
            Err(s) => { reach.extend(s); match self.chain(&out, &kin, *i, &goal, &calls, true) { Ok(c) => { value += 1; if value <= 10 { o += &format!("Only through a function that is passed on as a value (callback, task); whether and when it runs is not known:\n{}", self.draw(&c, b)) } } Err(s) => { none += 1; reach.extend(s) } } } } }
        if from.len() > 1 { o = format!("{direct} of {} functions `{a}` reach `{b}` by calls{}{}\n{o}", from.len(), if value > 0 { format!(", {value} more only through a passed-on function") } else { String::new() }, if direct > 10 || value > 10 { " (10 shown)" } else { "" }) } else if none > 0 { o = format!("No chain of calls from `{a}` to `{b}` in this project.\n") }
        if none + value > 0 { let mut open: Vec<String> = self.g.open.iter().filter(|x| x.from.is_some_and(|f| reach.contains(&f))).map(|x| format!("{} ({}:{})", x.name, self.src[x.file].path, x.line)).collect(); open.sort(); open.dedup();
            if !open.is_empty() { o += &format!("INCOMPLETE: {} call{} on the way could not be decided, a chain may go through them: {}{}\n", open.len(), if open.len() == 1 { "" } else { "s" }, open.iter().take(6).cloned().collect::<Vec<_>>().join(", "), if open.len() > 6 { ", …" } else { "" }) }
            let far = self.beyond_all(&to); if !far.is_empty() { o += &format!("INCOMPLETE: code that SCMT did not analyse uses `{b}`:\n{}", far.iter().take(4).map(|x| x.1.as_str()).collect::<String>()) }
            o += "Not followed: calls through function pointers and calls made inside libraries.\n"; o += self.skipped().trim_start(); }
        o
    }
    pub fn path_json(&self, a: &str, b: &str) -> Value {
        let goal: HashSet<usize> = self.find(b).into_iter().collect(); let (out, kin) = (self.out(), self.family()); let mut open = false; let calls = if goal.is_empty() { self.library(b) } else { vec![] };
        for values in [false, true] { for i in self.starts(a) { match self.chain(&out, &kin, i, &goal, &calls, values) { Ok(c) => return json!({"callback": values, "chain": c.iter().filter(|l| l.f != LIBRARY).map(|l| { let f = &self.g.funcs[l.f]; json!({"file": self.src[f.file].path, "name": f.name, "line": f.line, "macro": self.macro_(l.f), "at": l.at.map(|x| x.1)}) }).collect::<Vec<_>>()}), Err(s) => open |= self.g.open.iter().any(|x| x.from.is_some_and(|f| s.contains(&f))) } } }
        json!({"chain": null, "warning": open})
    }
}
