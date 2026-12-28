//! Search: keywords (BM25 over weighted fields) plus meaning (a small static word-vector model, built into the program).
use std::collections::{BTreeMap, HashMap};

// MinishLab's blink-code-16M-int8, files unchanged: `model2vec-rs` reads them too.
static VECTORS: &[u8] = include_bytes!("../models/model.safetensors");
static WORDS: &str = include_str!("../models/tokenizer.json");
const DIM: usize = 256;

pub struct Model { vocab: HashMap<String, usize>, data: &'static [u8], small: bool }
impl Model {
    /// The built-in model. Its word list takes longer to read than a small project takes to search: a server reads it once.
    pub fn built_in() -> &'static Self { static M: std::sync::OnceLock<Model> = std::sync::OnceLock::new(); M.get_or_init(|| Model::read(VECTORS, WORDS).unwrap()) }
    /// A model2vec model: one table of 256 numbers a word, as F32 or I8 (the vector is scaled to length 1 at the end, so I8 needs no scale).
    pub fn read(file: &'static [u8], words: &str) -> Result<Self, String> {
        let json = |b: &[u8]| serde_json::from_slice::<serde_json::Value>(b).map_err(|e| format!("search model: {e}"));
        let n = file.get(..8).map(|b| u64::from_le_bytes(b.try_into().unwrap()) as usize).ok_or("search model: file too short")?;
        let head = json(file.get(8..8 + n).ok_or("search model: file too short")?)?; let t = &head["embeddings"]; let data = &file[8 + n..];
        let small = match t["dtype"].as_str() { Some("F32") => false, Some("I8") => true, x => return Err(format!("search model: number type {x:?} is not supported, only F32 and I8")) };
        let vocab: HashMap<String, usize> = json(words.as_bytes())?["model"]["vocab"].as_object().ok_or("search model: no word list")?.iter().map(|(k, i)| (k.clone(), i.as_u64().unwrap_or(u64::MAX) as usize)).collect();
        let rows = t["shape"][0].as_u64().unwrap_or(0) as usize;
        if head.as_object().is_some_and(|h| h.keys().any(|k| k != "embeddings" && k != "__metadata__")) || t["shape"][1] != DIM || t["data_offsets"][0] != 0 || data.len() != rows * DIM * if small { 1 } else { 4 } || vocab.values().any(|i| *i >= rows) { return Err("search model: the table does not have the expected form".into()) }
        Ok(Model { vocab, data, small })
    }
    pub fn embed(&self, text: &str) -> Vec<f32> {
        let mut v = vec![0f32; DIM];
        for w in words(text) { let c: Vec<char> = w.chars().collect(); let mut i = 0; let mut ids = vec![];
            while i < c.len() { let mut j = c.len(); loop { if j == i { ids.clear(); i = c.len(); break } let s: String = c[i..j].iter().collect(); if let Some(x) = self.vocab.get(&if i > 0 { format!("##{s}") } else { s }) { ids.push(*x); i = j; break } j -= 1 } }
            for id in ids { if self.small { for (x, b) in v.iter_mut().zip(&self.data[id * DIM..]) { *x += *b as i8 as f32 } } else { for (x, b) in v.iter_mut().zip(self.data[id * DIM * 4..].chunks_exact(4)) { *x += f32::from_le_bytes(b.try_into().unwrap()) } } } }
        let l = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-9); v.iter_mut().for_each(|x| *x /= l); v
    }
}
/// Lower-case words; snake_case and camelCase names are split.
pub fn words(s: &str) -> Vec<String> {
    let mut v = vec![]; let mut c = String::new(); let mut low = false;
    for ch in s.chars() { if !ch.is_alphanumeric() { if !c.is_empty() { v.push(std::mem::take(&mut c)) } low = false; continue } if ch.is_uppercase() && low { v.push(std::mem::take(&mut c)) } low = ch.is_lowercase() || ch.is_numeric(); c.extend(ch.to_lowercase()); }
    if !c.is_empty() { v.push(c) } v
}
fn stem(w: &str) -> String {
    for (e, min) in [("ings", 4), ("ing", 4), ("ies", 3), ("ied", 3), ("ers", 4), ("ed", 4), ("es", 4), ("er", 5), ("s", 3), ("e", 4)] { if let Some(r) = w.strip_suffix(e) && r.len() >= min - 1 && !(e == "s" && r.ends_with('s')) { return if e.starts_with("ie") { r.to_string() + "y" } else { r.to_string() } } }
    w.to_string()
}
const STOP: &str = " a an the of to in on for is are be by with without and or not that this it its from at as how what which who when where do does i my should can could would will into each every any one there them they than then if so was were has have had been before after ";

pub struct Entry { pub fields: Vec<(f32, String)>, pub meaning: Vec<String>, pub weight: f32, pub doc: bool }
/// Scores in 0..=1, best first.
pub fn rank(model: &Model, entries: &[Entry], q: &str) -> Vec<(usize, f32)> {
    let ask: Vec<String> = { let mut v: Vec<String> = words(q).into_iter().filter(|w| !STOP.contains(&format!(" {w} "))).map(|w| stem(&w)).collect(); v.dedup(); v };
    // sorted by word: a sum of floats depends on its order, and the order of a HashMap changes from run to run
    let mut tf: Vec<BTreeMap<&str, f32>> = vec![]; let mut len = vec![]; let mut df: HashMap<&str, f32> = HashMap::new();
    for e in entries { let mut m: BTreeMap<&str, f32> = BTreeMap::new(); let mut l = 0.0;
        for (w, t) in &e.fields { // a word repeated all over a long body says little: each field counts a word at most twice
            let n = words(t); l += w.min(1.0) * n.len() as f32; let mut c: HashMap<&str, u8> = HashMap::new(); for x in n { let s = stem(&x); if let Some(a) = ask.iter().find(|a| **a == s) { let k = c.entry(a).or_default(); if *k < 2 { *k += 1; *m.entry(a).or_default() += w; } } } }
        for k in m.keys() { *df.entry(k).or_default() += 1.0; } tf.push(m); len.push(l); }
    let n = entries.len() as f32;
    // a section and a function differ in length: compare each with its own kind
    let mean = [false, true].map(|d| { let l: Vec<f32> = entries.iter().zip(&len).filter(|x| x.0.doc == d).map(|x| *x.1).collect(); (l.iter().sum::<f32>() / l.len().max(1) as f32).max(1.0) });
    let key: Vec<f32> = tf.iter().zip(&len).zip(entries).map(|((m, l), e)| m.iter().map(|(k, f)| ((n - df[k] + 0.5) / (df[k] + 0.5) + 1.0).ln() * f * 2.2 / (f + 1.2 * (0.4 + 0.6 * l / mean[e.doc as usize]))).sum()).collect();
    let qv = model.embed(q); let sem: Vec<f32> = entries.iter().map(|e| e.meaning.iter().map(|t| model.embed(t).iter().zip(&qv).map(|(a, b)| a * b).sum::<f32>()).fold(0.0, f32::max)).collect();
    let (km, sm) = (key.iter().cloned().fold(1e-6, f32::max), sem.iter().cloned().fold(1e-6, f32::max));
    // every section is a little like every question: for documents only what is above the average counts
    let floor = { let d: Vec<f32> = sem.iter().zip(entries).filter(|x| x.1.doc).map(|x| *x.0).collect(); d.iter().sum::<f32>() / d.len().max(1) as f32 };
    let sem: Vec<f32> = sem.iter().zip(entries).map(|(s, e)| if e.doc { ((s - floor) / (sm - floor).max(1e-6)).max(0.0) * sm } else { *s }).collect();
    let mut r: Vec<(usize, f32)> = (0..entries.len()).map(|i| (i, (0.5 * key[i] / km + 0.5 * (sem[i] / sm).max(0.0)) * entries[i].weight)).collect();
    r.sort_by(|a, b| b.1.total_cmp(&a.1)); r
}

#[cfg(test)]
mod tests {
    use super::*;
    fn file(kind: &str, data: Vec<u8>) -> &'static [u8] { let h = format!(r#"{{"embeddings":{{"dtype":"{kind}","shape":[2,256],"data_offsets":[0,{}]}}}}"#, data.len()); let mut v = (h.len() as u64).to_le_bytes().to_vec(); v.extend(h.bytes()); v.extend(data); v.leak() }
    const LIST: &str = r###"{"model":{"vocab":{"read":0,"##er":1}}}"###;
    #[test]
    fn both_number_types_give_the_same_vector() {
        let n: Vec<i8> = (0..512).map(|i| (i * 37 % 255 - 127) as i8).collect();
        let a = Model::read(file("I8", n.iter().map(|x| *x as u8).collect()), LIST).unwrap(); let b = Model::read(file("F32", n.iter().flat_map(|x| (*x as f32 / 127.0).to_le_bytes()).collect()), LIST).unwrap();
        assert!(a.embed("reader").iter().zip(b.embed("reader")).all(|(x, y)| (x - y).abs() < 1e-5)); assert_ne!(a.embed("reader"), a.embed("read"));
    }
    #[test]
    fn a_model_of_another_form_is_refused() {
        assert!(Model::read(file("F16", vec![0; 1024]), LIST).err().unwrap().contains("F16")); assert!(Model::read(file("I8", vec![0; 511]), LIST).is_err()); assert!(Model::read(&[1, 2], LIST).is_err());
    }
    #[test]
    fn the_same_question_gives_the_same_scores() {
        let e: Vec<Entry> = (0..40).map(|i| Entry { fields: vec![(3.0, format!("alpha beta{} gamma delta", i % 7)), (0.7, "epsilon zeta theta kappa lambda sigma omega".into())], meaning: vec![], weight: 1.0, doc: false }).collect();
        let ask = || rank(Model::built_in(), &e, "alpha beta3 gamma delta epsilon zeta theta kappa lambda sigma omega").into_iter().map(|(i, s)| (i, s.to_bits())).collect::<Vec<_>>();
        let first = ask(); for _ in 0..50 { assert_eq!(ask(), first) }
    }
}
