//! Round 8: SCMT's own loader against `model2vec-rs` on the same files. usage: compat8 FOLDER... (each with config.json too); lines of text on stdin
#[allow(dead_code)]
#[path = "../../../src/search.rs"]
mod search;
use std::io::Read;
fn main() {
    let mut t = String::new(); std::io::stdin().read_to_string(&mut t).unwrap(); let lines: Vec<String> = t.lines().map(String::from).collect();
    for d in std::env::args().skip(1) {
        let theirs = model2vec_rs::model::StaticModel::from_pretrained(&d, None, None, None).unwrap().encode(&lines);
        let ours = search::Model::read(std::fs::read(format!("{d}/model.safetensors")).unwrap().leak(), &std::fs::read_to_string(format!("{d}/tokenizer.json")).unwrap()).unwrap();
        let mut c: Vec<(f32, &str)> = lines.iter().zip(theirs).map(|(l, a)| { let b = ours.embed(l); let n = a.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-9); (a.iter().zip(&b).map(|(x, y)| x * y).sum::<f32>() / n, l.as_str()) }).collect();
        c.sort_by(|x, y| x.0.total_cmp(&y.0));
        println!("{d}: {} lines, lowest cosine {:.6}, below 0.9999: {}; lowest: {:?}", c.len(), c[0].0, c.iter().filter(|x| x.0 < 0.9999).count(), &c[..2]);
    }
}
