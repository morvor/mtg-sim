//! `referent-sweep`: who acts, who chooses, who pays, and from which zone, in every
//! compiled ability (`docs/agents/reports/referent-sweep-1.md`).
//!
//! * `referent-sweep --dump-ast OUT.jsonl` — every card's compiled abilities as JSON, one
//!   line per face (`{"card", "face", "abilities", "unsupported", "manual"}`), with the
//!   process-wide ability uids left out, for a whole-pool AST diff before and after a
//!   compiler change (`diff <(sort before) <(sort after)`).

use mtg_engine::card::CardDef;
use serde_json::Value as Json;
use std::collections::HashSet;
use std::io::Write;

/// Every card the data has (each name once), compiled.
pub fn all_defs() -> Vec<CardDef> {
    let mut seen = HashSet::new();
    mtg_data::cards()
        .iter()
        .filter(|c| seen.insert(c.name.to_lowercase()))
        .map(CardDef::from_scryfall)
        .collect()
}

/// `v` without any `"uid"` field (they come from a process-wide counter).
fn strip_uids(v: &mut Json) {
    match v {
        Json::Object(m) => {
            m.remove("uid");
            for x in m.values_mut() {
                strip_uids(x);
            }
        }
        Json::Array(a) => a.iter_mut().for_each(strip_uids),
        _ => {}
    }
}

/// One JSON line per face of `def`.
pub fn dump_lines(def: &CardDef) -> Vec<String> {
    def.faces
        .iter()
        .map(|f| {
            let mut abilities = serde_json::to_value(&f.chars.abilities).unwrap_or(Json::Null);
            strip_uids(&mut abilities);
            serde_json::json!({
                "card": def.name.as_str(),
                "face": f.chars.name.as_str(),
                "abilities": abilities,
                "unsupported": f.unsupported,
                "manual": f.manual,
            })
            .to_string()
        })
        .collect()
}

fn dump_ast(path: &str) {
    let defs = all_defs();
    let mut out = std::io::BufWriter::new(std::fs::File::create(path).unwrap_or_else(|e| {
        eprintln!("referent-sweep: can't write {path}: {e}");
        std::process::exit(1)
    }));
    let mut n = 0;
    for d in &defs {
        for l in dump_lines(d) {
            let _ = writeln!(out, "{l}");
            n += 1;
        }
    }
    eprintln!("{n} faces of {} cards written to {path}", defs.len());
}

pub fn run(args: &[String]) {
    let mut it = args.iter();
    while let Some(a) = it.next() {
        if a.as_str() == "--dump-ast" {
            let Some(p) = it.next() else {
                eprintln!("usage: mtg-tools referent-sweep --dump-ast OUT.jsonl");
                std::process::exit(2);
            };
            dump_ast(p);
            return;
        }
    }
    eprintln!("usage: mtg-tools referent-sweep --dump-ast OUT.jsonl");
    std::process::exit(2);
}
