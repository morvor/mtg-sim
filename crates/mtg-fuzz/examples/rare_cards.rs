//! Writes the card lists of the game target's second input format: `data/commanders.txt`,
//! the verified cards that can be a commander (CR 903.3; with the Brawl option only,
//! CR 903.12c, marked `B`), which takes compiling every card and so isn't done as a fuzz
//! process starts; and `data/rare-cards.txt`, the cards its rare-mechanics decks draw from:
//! verified cards (`docs/verified-cards.tsv`) with an ability that uses a *rare node*: an
//! AST variant (an effect, a cost part, a trigger condition, a keyword, a filter, a
//! duration, ...) that at most `--max-cards` verified cards use (5 by default). Random
//! decks draw mostly cards built from common nodes; these reach the engine code (the
//! interpreter's arms for those nodes) only a handful of cards reach.
//!
//! Nodes are read from each ability's structural fingerprint (`mtg_engine::structure`,
//! `docs/STRUCTURE_COVERAGE.md`): every `field:Variant` (or bare `Variant`) in it. The
//! structures themselves are no measure of rarity: 13,588 of the 16,741 structures of
//! verified cards are on a single card (a structure keeps every semantic choice), so
//! more than half the verified cards have one.
//!
//! ```sh
//! cargo run --release -p mtg-fuzz --example rare_cards -- --write
//! cargo run --release -p mtg-fuzz --example rare_cards -- --show "Saw It Coming"
//! ```
//!
//! Without `--write` it prints the counts only. Rerun after a tier refresh: the fuzzer
//! skips names that aren't verified any more, and misses cards newly verified.

use mtg_engine::kw::partner::can_be_commander;
use mtg_engine::structure;
use mtg_engine::CardDef;
use std::collections::{BTreeMap, BTreeSet};

/// The nodes of a fingerprint: each capitalized identifier, with the field it's the value
/// of (`effect:CounterSpell`), or alone when it isn't one.
fn nodes(fp: &str) -> BTreeSet<String> {
    let b = fp.as_bytes();
    let mut out = BTreeSet::new();
    let mut i = 0;
    while i < b.len() {
        if b[i].is_ascii_uppercase() && (i == 0 || !b[i - 1].is_ascii_alphanumeric()) {
            let start = i;
            while i < b.len() && (b[i].is_ascii_alphanumeric() || b[i] == b'_') {
                i += 1;
            }
            let ident = &fp[start..i];
            let field = if start > 0 && b[start - 1] == b':' {
                let mut f = start - 1;
                while f > 0 && (b[f - 1].is_ascii_alphanumeric() || b[f - 1] == b'_') {
                    f -= 1;
                }
                &fp[f..start]
            } else {
                ""
            };
            out.insert(format!("{field}{ident}"));
        } else {
            i += 1;
        }
    }
    out
}

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let write = args.iter().any(|a| a == "--write");
    let max_cards: usize = args
        .iter()
        .position(|a| a == "--max-cards")
        .and_then(|i| args.get(i + 1))
        .map(|v| v.parse().expect("--max-cards N"))
        .unwrap_or(5);
    let show = args
        .iter()
        .position(|a| a == "--show")
        .and_then(|i| args.get(i + 1));
    let pool: BTreeSet<&str> = mtg_fuzz::decks::pool()
        .iter()
        .map(|(n, _)| n.as_str())
        .collect();
    let mut by_card: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    let mut commanders = String::new();
    for c in mtg_data::cards().iter() {
        if !pool.contains(c.name.as_str()) || by_card.contains_key(&c.name) {
            continue;
        }
        let def = CardDef::from_scryfall(c);
        if can_be_commander(&def, false) {
            commanders.push_str(&format!("C\t{}\n", c.name));
        } else if can_be_commander(&def, true) {
            commanders.push_str(&format!("B\t{}\n", c.name));
        }
        let mut names: Vec<&str> = vec![def.name.as_str()];
        names.extend(def.faces.iter().map(|f| f.chars.name.as_str()));
        let mut ns = BTreeSet::new();
        for a in def.faces.iter().flat_map(|f| f.chars.abilities.iter()) {
            let fp = structure::fingerprint(a, &names);
            if show == Some(&c.name) {
                println!("{fp}");
            }
            ns.extend(nodes(&fp));
        }
        by_card.insert(c.name.clone(), ns);
    }
    let mut uses: BTreeMap<&str, usize> = BTreeMap::new();
    for ns in by_card.values() {
        for n in ns {
            *uses.entry(n.as_str()).or_default() += 1;
        }
    }
    if let Some(name) = show {
        for n in by_card.get(name).into_iter().flatten() {
            println!("{:>6}  {n}", uses[n.as_str()]);
        }
        return;
    }
    let rare_of = |max: usize| -> Vec<&String> {
        by_card
            .iter()
            .filter(|(_, ns)| ns.iter().any(|n| uses[n.as_str()] <= max))
            .map(|(n, _)| n)
            .collect()
    };
    for k in [1, 5, 10, 20, 50] {
        println!(
            "nodes used by at most {k:>2} verified cards: {:>5} of {}, on {:>5} of {} cards",
            uses.values().filter(|u| **u <= k).count(),
            uses.len(),
            rare_of(k).len(),
            by_card.len()
        );
    }
    if write {
        let rare = rare_of(max_cards);
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/data/rare-cards.txt");
        let mut out = format!(
            "# Verified cards with an ability using an AST node at most {max_cards} verified cards use\n\
             # ({} of {} verified cards; {} of {} nodes). Generated by\n\
             # `cargo run --release -p mtg-fuzz --example rare_cards -- --write`; do not edit.\n",
            rare.len(),
            by_card.len(),
            uses.values().filter(|u| **u <= max_cards).count(),
            uses.len()
        );
        for n in rare {
            out.push_str(n);
            out.push('\n');
        }
        std::fs::write(path, out).expect("write data/rare-cards.txt");
        println!("wrote {path}");
        let path = concat!(env!("CARGO_MANIFEST_DIR"), "/data/commanders.txt");
        let out = format!(
            "# Verified cards that can be a commander (C), or only with the Brawl option (B).\n\
             # Generated by `cargo run --release -p mtg-fuzz --example rare_cards -- --write`; do not edit.\n{commanders}"
        );
        std::fs::write(path, out).expect("write data/commanders.txt");
        println!("wrote {path}");
    }
}
