//! The bugs of docs/ROUNDTRIP.md's table, recreated (`known_bugs.tsv`): the probe's recall.
//!
//! The commits before most of the fixes aren't in the repository's (shallow) history, so
//! each old misreading is compiled from a text that means what the bug read, or made by
//! editing the compiled ability. The probe then compares it with the card's real text.

use mtg_data::scryfall::ScryfallCard;
use mtg_engine::ability::{Ability, AbilityDef};
use mtg_engine::card::CardDef;
use std::sync::Arc;

const TSV: &str = include_str!("known_bugs.tsv");

pub struct Known {
    /// Row of the bug table.
    pub row: usize,
    pub card: &'static str,
    pub how: &'static str,
    find: String,
    replace: String,
}

pub fn all() -> Vec<Known> {
    TSV.lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            assert_eq!(f.len(), 5, "known_bugs.tsv: {l}");
            Known {
                row: f[0].parse().expect("row"),
                card: f[1],
                how: f[2],
                find: f[3].replace("\\n", "\n"),
                replace: f[4].replace("\\n", "\n"),
            }
        })
        .collect()
}

impl Known {
    /// Why an "engine" bug isn't in the compiled ability.
    pub fn why(&self) -> &str {
        &self.replace
    }

    /// The card with its real text and the abilities the bug gave it, or why that can't be
    /// made; `None` for a bug that wasn't in the compiled ability.
    pub fn misread(&self) -> Option<Result<CardDef, String>> {
        let card = || {
            mtg_data::cards()
                .iter()
                .find(|c| c.name == self.card)
                .ok_or_else(|| "no such card".to_string())
        };
        match self.how {
            "engine" => None,
            "text" => Some(card().and_then(|c| self.from_text(c))),
            "ast" | "drop" => Some(card().and_then(|c| self.from_ast(c))),
            how => Some(Err(format!("unknown how {how}"))),
        }
    }

    fn from_text(&self, c: &ScryfallCard) -> Result<CardDef, String> {
        let right = CardDef::from_scryfall(c);
        let mut c = c.clone();
        let mut n = 0;
        let mut edit = |t: &mut Option<String>| {
            if let Some(t) = t.as_mut().filter(|t| t.contains(&self.find)) {
                *t = t.replacen(&self.find, &self.replace, 1);
                n += 1;
            }
        };
        match &mut c.card_faces {
            Some(f) if !f.is_empty() => f.iter_mut().for_each(|f| edit(&mut f.oracle_text)),
            _ => edit(&mut c.oracle_text),
        }
        if n != 1 {
            return Err(format!("{n} faces have {:?}", self.find));
        }
        let mut wrong = CardDef::from_scryfall(&c);
        if !wrong.is_fully_supported() {
            return Err(format!("doesn't compile: {:?}", wrong.unsupported_text()));
        }
        for (w, r) in wrong.faces.iter_mut().zip(&right.faces) {
            w.chars.rules_text = r.chars.rules_text.clone();
        }
        Ok(wrong)
    }

    fn from_ast(&self, c: &ScryfallCard) -> Result<CardDef, String> {
        let mut def = CardDef::from_scryfall(c);
        let mut n = 0;
        for f in &mut def.faces {
            let edited: Vec<Ability> = f
                .chars
                .abilities
                .iter()
                .filter_map(|a| {
                    // (Through a `Value`: its keys are sorted, as `referent-sweep --dump-ast`
                    // prints them.)
                    let json = match serde_json::to_value(a.as_ref()) {
                        Ok(v) => v.to_string(),
                        Err(e) => return Some(Err(e.to_string())),
                    };
                    let finds: Vec<&str> = self.find.split(" && ").collect();
                    if n > 0 || !finds.iter().all(|f| json.contains(f)) {
                        return Some(Ok(a.clone()));
                    }
                    n += 1;
                    if self.how == "drop" {
                        return None;
                    }
                    let json = finds
                        .iter()
                        .zip(self.replace.split(" && "))
                        .fold(json.clone(), |j, (f, r)| j.replacen(f, r, 1));
                    let edited = serde_json::from_str::<AbilityDef>(&json)
                        .map(Arc::new)
                        .map_err(|e| format!("edited ability: {e}"));
                    Some(edited)
                })
                .collect::<Result<_, String>>()?;
            f.chars.abilities = edited;
        }
        if n != 1 {
            return Err(format!("no ability has {:?}", self.find));
        }
        Ok(def)
    }
}
