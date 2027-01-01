//! Compares our engine's replacement and prevention pipeline (CR 614–616) with the
//! clean-room reference `mtg-replace-ref` (README.md).

pub mod ast;
pub mod compare;
pub mod corpus;
pub mod damage;
pub mod pool;
pub mod scenarios;
pub mod translate;

use compare::{Comparison, Status};
use mtg_engine::replace_log::Record;
use std::collections::BTreeMap;

/// Compares every group of `records`.
pub fn compare_records(records: &[Record]) -> Vec<Comparison> {
    let records = &*translate::without_replaced_losses(records);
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

/// How many of the effects left out a summary names.
const LEFT_OUT_SHOWN: usize = 10;

/// Counts of a run: compared (agreeing / disagreeing), trivial, skipped by reason.
#[derive(Default, Debug)]
pub struct Summary {
    pub agree: usize,
    pub disagree: usize,
    /// Disagreements a registered reading explains, by register entry.
    pub readings: BTreeMap<String, usize>,
    pub trivial: usize,
    pub skipped: BTreeMap<String, usize>,
    /// Groups whose comparison panicked (counted, not compared: the run fails on any), by
    /// label and message.
    pub panicked: BTreeMap<String, usize>,
    /// Groups with an effect that existed and that neither side had
    /// (`Comparison::left_out`), compared and trivial ones, and how many by effect.
    pub left_out: (usize, usize),
    pub effects_left_out: BTreeMap<String, usize>,
}

impl Summary {
    /// Runs `compare` (the comparison of the group `label`), catching a panic: counted in
    /// `panicked` and `None`, so one group doesn't end the run (work item
    /// harness-robustness-1).
    pub fn compare_guarded(
        &mut self,
        label: &str,
        compare: impl FnOnce() -> Comparison,
    ) -> Option<Comparison> {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(compare)) {
            Ok(c) => Some(c),
            Err(p) => {
                let m = p
                    .downcast_ref::<&str>()
                    .map(|s| s.to_string())
                    .or_else(|| p.downcast_ref::<String>().cloned())
                    .unwrap_or_else(|| "panic".into());
                let m: String = m.chars().take(80).collect();
                *self.panicked.entry(format!("{label}: {m}")).or_insert(0) += 1;
                None
            }
        }
    }

    pub fn add(&mut self, c: &Comparison) {
        if !c.left_out.is_empty() && !matches!(c.status, Status::Skipped(_)) {
            match c.status {
                Status::Trivial => self.left_out.1 += 1,
                _ => self.left_out.0 += 1,
            }
            if std::env::var_os("MTG_REPLACE_COMPARE_DEBUG").is_some() {
                eprintln!("left out {} {:?}: {:?}", c.label, c.left_out, c.ours);
            }
            for e in &c.left_out {
                *self.effects_left_out.entry(e.clone()).or_insert(0) += 1;
            }
        }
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
        if self.left_out != (0, 0) {
            println!(
                "  groups with an effect that exists, isn't translated and wasn't offered: {} compared, {} trivial",
                self.left_out.0, self.left_out.1
            );
            let mut v: Vec<(&String, &usize)> = self.effects_left_out.iter().collect();
            v.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
            for (e, n) in v.iter().take(LEFT_OUT_SHOWN) {
                let e: String = e.chars().take(100).collect();
                println!("  left out {n:5}  {e}");
            }
        }
        if !self.panicked.is_empty() {
            println!(
                "  comparisons that panicked: {} (the run fails)",
                self.panicked.values().sum::<usize>()
            );
            for (r, n) in &self.panicked {
                println!("  panicked {n:6}  {r}");
            }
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
