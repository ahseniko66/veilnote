//! Data-driven checks over the generated, labelled messages in ../data (train, val, test).
//! Run `cargo test -- --nocapture` to print the precision/recall table.

use serde::Deserialize;
use std::{collections::BTreeMap, fs};
use veilnote_core::scan::scan;

#[derive(Deserialize)]
struct Ent {
    #[serde(rename = "type")]
    kind: String,
    text: String,
    start: usize,
    end: usize,
}
#[derive(Deserialize)]
struct Row {
    text: String,
    entities: Vec<Ent>,
}
#[derive(Default, Clone, Copy)]
struct S {
    tp: u32,
    fp: u32,
    fnn: u32,
}

fn load(name: &str) -> Vec<Row> {
    let p = format!("{}/../data/{}.jsonl", env!("CARGO_MANIFEST_DIR"), name);
    fs::read_to_string(&p)
        .unwrap_or_else(|_| panic!("missing {p}; run data_gen/generate.py"))
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).unwrap())
        .collect()
}

fn score(rows: &[Row]) -> BTreeMap<String, S> {
    let mut m: BTreeMap<String, S> = BTreeMap::new();
    for r in rows {
        let hits = scan(&r.text);
        let mut used = vec![false; hits.len()];
        for e in &r.entities {
            let found = hits.iter().enumerate().position(|(i, h)| {
                !used[i] && h.kind == e.kind && h.start == e.start && h.end == e.end
            });
            match found {
                Some(i) => {
                    used[i] = true;
                    m.entry(e.kind.clone()).or_default().tp += 1
                }
                None => m.entry(e.kind.clone()).or_default().fnn += 1,
            }
        }
        for (i, h) in hits.iter().enumerate() {
            if !used[i] {
                m.entry(h.kind.to_string()).or_default().fp += 1
            }
        }
    }
    m
}

fn show(title: &str, m: &BTreeMap<String, S>) -> (f64, f64) {
    eprintln!("\n{title}");
    let (mut tp, mut fp, mut fnn) = (0, 0, 0);
    for (k, s) in m {
        let p = s.tp as f64 / (s.tp + s.fp).max(1) as f64;
        let r = s.tp as f64 / (s.tp + s.fnn).max(1) as f64;
        eprintln!(
            "  {k:<15} precision {p:.2}  recall {r:.2}  (tp {} fp {} fn {})",
            s.tp, s.fp, s.fnn
        );
        tp += s.tp;
        fp += s.fp;
        fnn += s.fnn;
    }
    let (p, r) = (
        tp as f64 / (tp + fp).max(1) as f64,
        tp as f64 / (tp + fnn).max(1) as f64,
    );
    eprintln!("  OVERALL         precision {p:.2}  recall {r:.2}");
    (p, r)
}

#[test]
fn every_label_matches_its_text() {
    let mut n = 0;
    for name in ["train", "val", "test"] {
        for r in load(name) {
            let chars: Vec<char> = r.text.chars().collect();
            for e in &r.entities {
                let got: String = chars[e.start..e.end].iter().collect();
                assert_eq!(got, e.text, "bad span in {name}: {}", r.text);
                n += 1;
            }
        }
    }
    eprintln!("\nchecked {n} labelled spans");
}

#[test]
fn heldout_test_set_precision_is_high() {
    let (p, recall) = show(
        "held-out test set (unseen phrasings)",
        &score(&load("test")),
    );
    assert!(p >= 0.99, "precision {p}");
    assert!(recall >= 0.64);
}

#[test]
fn all_data_per_type_quality() {
    let mut rows = load("train");
    rows.extend(load("val"));
    rows.extend(load("test"));
    let m = score(&rows);
    let (p, recall) = show(&format!("all {} messages", rows.len()), &m);
    assert!(recall >= 0.60);
    assert!(p >= 0.99, "precision {p}");
    for (kind, min) in [
        ("EMAIL", 0.98),
        ("PHONE", 0.98),
        ("ID_NUMBER", 0.98),
        ("CRYPTO_ADDRESS", 0.98),
        ("DATE_OF_BIRTH", 0.98),
        ("FINANCIAL", 0.98),
    ] {
        let s = m[kind];
        let r = s.tp as f64 / (s.tp + s.fnn).max(1) as f64;
        assert!(r >= min, "{kind} recall {r} < {min}");
    }
}
