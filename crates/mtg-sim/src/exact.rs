//! Legal-action exactness at scale (`mtg_api::exact`, `docs/PROPERTIES.md`, property 9;
//! property 10, the layers' independence from order, at the same decisions):
//! `mtg-sim --properties --property actions` over random games, and `mtg-sim --every-card
//! --exact N` inside the every-card fuzz (every `N`th priority decision of each player).

use mtg_api::exact::{Kind, Record, Summary};
use std::collections::BTreeMap;

/// The findings of many games, those about the same card and action counted together.
#[derive(Default)]
pub struct Tally {
    pub summary: Summary,
    pub games: u64,
    found: BTreeMap<(Kind, String), (u64, String, String)>,
}

impl Tally {
    /// Adds what a game's agents found; `repro` replays that game.
    pub fn add(&mut self, r: &Record, repro: &str) {
        self.games += 1;
        self.summary.merge(&r.summary);
        for (turn, f) in &r.findings {
            let e = self
                .found
                .entry((f.kind, f.subject.clone()))
                .or_insert_with(|| (0, format!("turn {turn}: {}", f.detail), repro.to_string()));
            e.0 += 1;
            // (As they're found too: a run over many games takes a while.)
            if e.0 == 1 {
                eprintln!("found: {:?}: {}; {}; {repro}", f.kind, f.subject, e.1);
            }
        }
        if self.games % 20 == 0 {
            self.write_reasons();
        }
    }

    /// Prints the findings and the counts; whether there were findings.
    /// `MTG_EXACT_REASONS=FILE` also gets, for each reason that takes a look at the card
    /// to check, the cards it was given for.
    pub fn report(&self) -> bool {
        for ((kind, subject), (n, detail, repro)) in &self.found {
            println!("VIOLATION: {kind:?} ({n}): {subject}; {detail}\n  reproduce: {repro}");
        }
        let s = &self.summary;
        println!(
            "actions: {} games, {} priority decisions, {} things tried, {} listed ({} completed \
             by the default choices), {} violations",
            self.games,
            s.decisions,
            s.tried,
            s.listed,
            s.by_default,
            self.found.len()
        );
        println!(
            "layers: {} objects' characteristics computed again in another order",
            s.reordered
        );
        for (r, n) in &s.reasons {
            println!("  {n:>9}  {r}");
        }
        self.write_reasons();
        !self.found.is_empty()
    }

    fn write_reasons(&self) {
        let s = &self.summary;
        if let Ok(path) = std::env::var("MTG_EXACT_REASONS") {
            let mut v: Vec<String> = s
                .to_look_at
                .iter()
                .map(|((r, c), n)| format!("{r}\t{n}\t{}", c.replace(['\n', '\t'], " ")))
                .collect();
            v.sort();
            if let Err(e) = std::fs::write(&path, v.join("\n")) {
                eprintln!("can't write {path}: {e}");
            }
        }
    }
}
