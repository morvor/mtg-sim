//! Compares our engine's replacement and prevention pipeline (CR 614–616) with the
//! clean-room reference `mtg-replace-ref` (README.md).

pub mod ast;
pub mod compare;
pub mod corpus;
pub mod pool;
pub mod scenarios;
pub mod translate;

use compare::{Comparison, Status};
use mtg_engine::replace_log::Record;
use std::collections::BTreeMap;

/// Compares every group of `records`.
pub fn compare_records(records: &[Record]) -> Vec<Comparison> {
    let afters = translate::afters(records);
    translate::groups(records)
        .iter()
        .map(|g| {
            let after = g.primary[0]
                .batch
                .and_then(|b| afters.get(&(g.label.clone(), b)).copied());
            compare::compare(g, after)
        })
        .collect()
}

/// Counts of a run: compared (agreeing / disagreeing), trivial, skipped by reason.
#[derive(Default, Debug)]
pub struct Summary {
    pub agree: usize,
    pub disagree: usize,
    /// Disagreements a registered reading explains, by register entry.
    pub readings: BTreeMap<String, usize>,
    pub trivial: usize,
    pub skipped: BTreeMap<String, usize>,
}

impl Summary {
    pub fn add(&mut self, c: &Comparison) {
        match &c.status {
            Status::Agree => self.agree += 1,
            Status::Disagree(_) => {
                self.disagree += 1;
                if let Some(id) = c.reading {
                    *self.readings.entry(id.to_string()).or_insert(0) += 1;
                }
            }
            Status::Trivial => self.trivial += 1,
            Status::Skipped(r) => *self.skipped.entry(r.clone()).or_insert(0) += 1,
        }
    }
    pub fn print(&self, source: &str) {
        let skipped: usize = self.skipped.values().sum();
        println!(
            "{source}: compared {} (agree {}, disagree {}), trivial {}, skipped {}",
            self.agree + self.disagree,
            self.agree,
            self.disagree,
            self.trivial,
            skipped
        );
        let registered: usize = self.readings.values().sum();
        println!(
            "  disagreements: {} at registered readings, {} to triage",
            registered,
            self.disagree - registered
        );
        for (r, n) in &self.readings {
            println!("  reading {n:6}  {r}");
        }
        // By kind of reason: the effects and restrictions outside the corpus summed up.
        let mut kinds: BTreeMap<&str, (usize, usize)> = BTreeMap::new();
        for (r, n) in &self.skipped {
            let k = r.split(':').next().unwrap_or(r);
            let e = kinds.entry(k).or_default();
            e.0 += n;
            e.1 += 1;
        }
        for (k, (n, distinct)) in &kinds {
            if *distinct > 1 {
                println!("  skipped {n:6}  {k}: ({distinct} sources)");
            }
        }
        let mut v: Vec<(&String, &usize)> = self.skipped.iter().collect();
        v.sort_by(|a, b| b.1.cmp(a.1));
        // Every reason other than an effect or restriction outside the corpus, then the
        // largest of those.
        let untranslated = |r: &str| r.starts_with("untranslated");
        for (r, n) in v.iter().filter(|(r, _)| !untranslated(r)) {
            println!("  skipped {n:6}  {r}");
        }
        for (r, n) in v.iter().filter(|(r, _)| untranslated(r)).take(60) {
            println!("  skipped {n:6}  {r}");
        }
    }
}
