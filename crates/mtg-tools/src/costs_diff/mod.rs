//! `costs-diff`: differential testing of the engine's costs (CR 601.2b–h, 602.2b, 118,
//! 107.3, 202.3) against the clean-room reference implementation `crates/mtg-costs-ref`
//! (work item nversion-costs-2).
//!
//! The engine records each spell cast and ability activated once its total cost is
//! determined (`mtg_engine::costs_export`); this module translates each record into the
//! reference's model (`model.rs`) and runs the reference:
//!
//! - **total cost**: every total cost the engine's locked-in cost stands for (its hybrid
//!   symbols, and its Phyrexian symbols whose payment wasn't announced, each way) must be a
//!   total the reference reaches from the same base, additional costs, X and cost changes,
//!   over the announcements of hybrid and Phyrexian symbols the engine's leave open and
//!   every order of reductions (`all_spell_total_costs` / `all_ability_total_costs`);
//! - **order of reductions**: the engine's total before the ways of paying its hybrid and
//!   Phyrexian symbols are announced, paid the cheapest way, leaves no more to pay than the
//!   cheapest total the reference reaches with them announced as they were, the 2 life paid for
//!   a Phyrexian symbol counted as the mana they replace (CR 601.2f,
//!   `cost-reduction-order-asked-when-totals-differ`; a spell or ability whose player chose an
//!   order that costs more isn't compared here);
//! - **hybrid halves offered**: for every announcement of the halves of the cost's hybrid
//!   symbols (CR 601.2b) the cheapest total the reference reaches must be one of those the
//!   engine lets the player choose from by announcing the halves;
//! - **mana value** of the spell on the stack (CR 202.3, 202.3e);
//! - **X offered**: X one more than the greatest the engine offered must be one the
//!   reference can't pay, unless the engine's own check of the targets, prohibitions and
//!   the text rules it out (its total cost from the cost changes the engine applied at that
//!   X, recorded with it, and with each choice of targets when it can pay for none);
//! - **payability**: the engine's verdict (`can_pay_cost`) and whether it paid, against the
//!   reference's `can_pay`;
//! - **payment replay**: the engine's payment (mana abilities activated with the mana
//!   they made, permanents tapped, sacrificed, cards discarded and exiled, delve, convoke,
//!   improvise, mana spent and left, life) replayed through the reference's decisions
//!   (`pay` with a policy that answers each decision as the engine's payment did,
//!   backtracking where the engine's record doesn't say which of several equivalent
//!   choices it made; the answers found are then replayed again with
//!   `Policy::Scripted`): it must be legal and lead to the same payment.
//!
//! ```text
//! mtg-tools costs-diff --snapshots DIR   # records of the engine's tests (MTG_COSTS_SNAPSHOT=DIR cargo test --workspace)
//! mtg-tools costs-diff --games N [--seed S] [--jobs J] [--turns T] [--game-timeout SECS]   # random games of cost-heavy decks
//! mtg-tools costs-diff --scenarios       # the reference's own test inputs, rebuilt with real cards
//! mtg-tools costs-diff --state FILE      # one record (as dumped)
//! ```
//! Options: `--show N` disagreements printed in full (default 20), `--dump DIR` writes every
//! disagreeing record there, `--show-known` prints every disagreement a registered reading
//! explains (`known.rs`), `--quiet`.
//! `--game-timeout SECS` (`--games`, default 300): a game still running after that long is
//! reported as a HANG with its seed (and `hang_seed_N.json` in the `--dump` directory) and
//! left behind while the run goes on (after 3 HANGs no more games start); the run then
//! exits 1 (`crate::game_guard`, work item ci-5). With `--snapshots`, a record whose
//! comparison panics is counted as an error (and dumped as `panic_*.json`), and the run goes
//! on to the other records.

pub mod games;
pub mod known;
pub mod model;
pub mod scenarios;

use mtg_costs_ref::*;
use serde_json::{json, Value as J};
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// One disagreement.
#[derive(Debug, Clone)]
pub struct Mismatch {
    pub field: String,
    pub engine: J,
    pub reference: J,
    pub detail: String,
}

#[derive(Default)]
pub struct Outcome {
    pub mismatches: Vec<Mismatch>,
    pub known: Vec<(Mismatch, &'static str)>,
    /// Checks not made within the record, by reason.
    pub partial: Vec<String>,
    pub checks: usize,
    /// The checks made, by kind.
    pub by_kind: BTreeMap<&'static str, usize>,
}

impl Outcome {
    fn check(&mut self, kind: &'static str) {
        self.checks += 1;
        *self.by_kind.entry(kind).or_default() += 1;
    }

    fn uncheck(&mut self, kind: &'static str) {
        self.checks -= 1;
        *self.by_kind.entry(kind).or_default() -= 1;
    }
}

pub enum Failure {
    Skip(String),
    Error(String),
}

/// The most announcements (hybrid halves × Phyrexian payments) explored per record.
const ANNOUNCEMENT_CAP: usize = 256;
/// The most runs of the payment replay's backtracking.
const REPLAY_RUNS: usize = 400;

/// A total cost reduced to what both sides can state: mana by kind (generic including
/// restricted generic), life, loyalty, unpayable, the kinds of the other parts.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Key {
    pub unpayable: bool,
    pub generic: u64,
    pub snow: u64,
    pub colorless: u64,
    pub colored: [u64; 5],
    pub life: u64,
    pub loyalty: Option<i64>,
    pub other: Vec<String>,
}

impl Key {
    pub fn text(&self) -> String {
        if self.unpayable {
            return "unpayable".into();
        }
        let mut s = String::new();
        if self.generic > 0 {
            s.push_str(&format!("{{{}}}", self.generic));
        }
        for _ in 0..self.snow.min(20) {
            s.push_str("{S}");
        }
        for _ in 0..self.colorless.min(20) {
            s.push_str("{C}");
        }
        for (i, l) in ["W", "U", "B", "R", "G"].iter().enumerate() {
            for _ in 0..self.colored[i].min(20) {
                s.push_str(&format!("{{{l}}}"));
            }
        }
        if s.is_empty() {
            s.push_str("{0}");
        }
        if self.life > 0 {
            s.push_str(&format!(" +{} life", self.life));
        }
        if let Some(l) = self.loyalty {
            s.push_str(&format!(" loyalty {l:+}"));
        }
        if !self.other.is_empty() {
            s.push_str(&format!(" +{}", self.other.join(",")));
        }
        s
    }
}

fn other_name(c: &NonManaCost) -> &'static str {
    match c {
        NonManaCost::Sacrifice { .. } | NonManaCost::SacrificeSpecific(_) => "Sacrifice",
        NonManaCost::SacrificeSelf => "SacrificeSelf",
        NonManaCost::Discard { .. } => "Discard",
        NonManaCost::ExileFromHand { .. } | NonManaCost::ExileFromGraveyard { .. } => "Exile",
        NonManaCost::TapUntapped { .. } => "TapUntapped",
        NonManaCost::TapSelf => "Tap",
        NonManaCost::UntapSelf => "Untap",
        NonManaCost::RemoveCountersSelf { .. } => "RemoveCounters",
        NonManaCost::PutCountersSelf { .. } => "AddCounters",
    }
}

pub fn ref_key(t: &TotalCost) -> Key {
    let mut other: Vec<String> = t.other.iter().map(|c| other_name(c).to_string()).collect();
    other.sort();
    Key {
        unpayable: t.unpayable,
        generic: t.mana.generic.saturating_add(t.mana.restricted),
        snow: t.mana.snow,
        colorless: t.mana.colorless,
        colored: t.mana.colored,
        life: t.life,
        loyalty: t.loyalty,
        other,
    }
}

fn color_index(c: char) -> Option<usize> {
    "WUBRG".find(c)
}

/// Every concrete total cost the engine's locked-in total stands for: each hybrid symbol
/// paid with either half, each Phyrexian symbol still open with mana or 2 life.
pub fn engine_keys(total: &J) -> Result<BTreeSet<Key>, String> {
    let mut base = Key {
        unpayable: total["unpayable"].as_bool().unwrap_or(false),
        generic: 0,
        snow: 0,
        colorless: 0,
        colored: [0; 5],
        life: total["life"].as_u64().unwrap_or(0),
        loyalty: total["loyalty"].as_i64(),
        other: total["other"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|x| x.as_str().map(String::from))
            .collect(),
    };
    base.other.sort();
    // Flexible symbols: each a list of alternatives, applied to a key.
    type Alt = Box<dyn Fn(&mut Key)>;
    let mut flex: Vec<Vec<Alt>> = Vec::new();
    for s in total["symbols"].as_array().into_iter().flatten() {
        let s = s.as_str().unwrap_or("");
        let body = s.trim_start_matches('{').trim_end_matches('}');
        let parts: Vec<&str> = body.split('/').collect();
        let one = |p: &str| -> Result<Alt, String> {
            if let Ok(n) = p.parse::<u64>() {
                return Ok(Box::new(move |k: &mut Key| k.generic += n));
            }
            match p {
                "C" => Ok(Box::new(|k: &mut Key| k.colorless += 1)),
                "S" => Ok(Box::new(|k: &mut Key| k.snow += 1)),
                "P" => Ok(Box::new(|k: &mut Key| k.life += 2)),
                c if c.len() == 1 => {
                    let i = color_index(c.chars().next().unwrap_or('?'))
                        .ok_or_else(|| format!("symbol {s}"))?;
                    Ok(Box::new(move |k: &mut Key| k.colored[i] += 1))
                }
                _ => Err(format!("symbol {s}")),
            }
        };
        match parts.as_slice() {
            [p] => one(p)?(&mut base),
            [a, b] => flex.push(vec![one(a)?, one(b)?]),
            [a, b, "P"] => flex.push(vec![one(a)?, one(b)?, one("P")?]),
            _ => return Err(format!("symbol {s}")),
        }
    }
    let mut out = BTreeSet::new();
    let n: usize = flex.iter().map(|f| f.len()).product();
    if n > ANNOUNCEMENT_CAP {
        return Err("too many ways to pay the engine's total".into());
    }
    for mut i in 0..n {
        let mut k = base.clone();
        for f in &flex {
            f[i % f.len()](&mut k);
            i /= f.len();
        }
        out.insert(k);
    }
    Ok(out)
}

/// The announcement choices for one symbol of the announced costs.
#[derive(Clone)]
enum Way {
    Hybrid(Vec<HybridHalf>),
    Phyrexian(Vec<PhyPay>),
}

/// Every announcement of the hybrid and Phyrexian symbols the engine's record leaves
/// open, in the reference's order (`phyrexian`: the engine's announced ways, in order).
pub(crate) fn announcements(
    costs: &[ManaCost],
    phyrexian: &J,
    x: u64,
) -> Result<Vec<Announcement>, String> {
    let ways_engine: Vec<String> = phyrexian
        .as_array()
        .into_iter()
        .flatten()
        .map(|w| w["way"].as_str().unwrap_or("auto").to_string())
        .collect();
    let mut ways: Vec<Way> = Vec::new();
    let mut k = 0;
    for c in costs {
        for s in &c.symbols {
            match *s {
                Symbol::Hybrid(a, b) => ways.push(Way::Hybrid(vec![a, b])),
                Symbol::Phyrexian(c) | Symbol::HybridPhyrexian(c, _) => {
                    let mut all = vec![PhyPay::Mana(c)];
                    if let Symbol::HybridPhyrexian(_, d) = *s {
                        all.push(PhyPay::Mana(d));
                    }
                    all.push(PhyPay::Life);
                    let w = ways_engine.get(k).map(String::as_str).unwrap_or("auto");
                    k += 1;
                    let pick = match w {
                        "life" => vec![PhyPay::Life],
                        m if m.starts_with("mana:") => {
                            vec![PhyPay::Mana(model::color(&m[5..])?)]
                        }
                        _ => all,
                    };
                    ways.push(Way::Phyrexian(pick));
                }
                _ => {}
            }
        }
    }
    let n: usize = ways
        .iter()
        .map(|w| match w {
            Way::Hybrid(v) => v.len(),
            Way::Phyrexian(v) => v.len(),
        })
        .product();
    if n > ANNOUNCEMENT_CAP {
        return Err("too many announcements".into());
    }
    let mut out = Vec::new();
    for mut i in 0..n {
        let mut a = Announcement {
            x,
            ..Default::default()
        };
        for w in &ways {
            match w {
                Way::Hybrid(v) => {
                    a.hybrid.push(v[i % v.len()]);
                    i /= v.len();
                }
                Way::Phyrexian(v) => {
                    a.phyrexian.push(v[i % v.len()]);
                    i /= v.len();
                }
            }
        }
        out.push(a);
    }
    Ok(out)
}

/// What the record asks the reference to determine: the game, and how to determine a
/// total from an announcement.
pub struct Subject {
    pub game: Game,
    pub card: Option<Card>,
    pub source: Option<ObjId>,
    pub payer: PlayerId,
    pub costs: Vec<ManaCost>,
}

impl Subject {
    pub fn all_totals(&self, ann: &Announcement) -> Result<Vec<TotalCost>, CostError> {
        match &self.card {
            Some(c) => {
                let s = SpellCast {
                    game: &self.game,
                    caster: self.payer,
                    card: c,
                    zone: Zone::Hand,
                };
                all_spell_total_costs(&s, ann)
            }
            None => all_ability_total_costs(
                &self.game,
                self.payer,
                self.source.unwrap_or(ObjId(0)),
                0,
                ann,
            ),
        }
    }
    pub fn mana_value(&self, ann: &Announcement) -> Option<u64> {
        let c = self.card.as_ref()?;
        let s = SpellCast {
            game: &self.game,
            caster: self.payer,
            card: c,
            zone: Zone::Hand,
        };
        spell_total_cost(&s, ann, &mut Policy::First)
            .ok()
            .map(|o| o.mana_value)
    }
}

pub(crate) fn x_in(costs: &[ManaCost]) -> bool {
    costs.iter().any(|c| c.has_x())
}

/// Builds the reference's subject from a record.
pub fn subject(rec: &J) -> Result<Subject, String> {
    let payer = PlayerId(rec["payer"].as_u64().unwrap_or(0) as u32);
    let mut game = model::game(rec)?;
    match rec["kind"].as_str() {
        Some("cast") => {
            let (effects, own) = model::effects(rec, true)?;
            for e in effects {
                game.other_effects.push((payer, e));
            }
            let card = model::spell(rec, payer, &own)?;
            let costs = model::announced_costs(&card);
            Ok(Subject {
                game,
                card: Some(card),
                source: None,
                payer,
                costs,
            })
        }
        Some("activate") => {
            let (effects, _) = model::effects(rec, false)?;
            for e in effects {
                game.other_effects.push((payer, e));
            }
            let src = ObjId(rec["source"].as_u64().unwrap_or(0) as u32);
            let base = model::cost_spec(&rec["base"])?;
            let costs: Vec<ManaCost> = base.mana.iter().cloned().collect();
            let mut ab = ActivatedAbility::new("a", base);
            if !rec["x_colors"].is_null() {
                ab.x_colors = Some(
                    rec["x_colors"]
                        .as_array()
                        .into_iter()
                        .flatten()
                        .map(|c| model::color(c.as_str().unwrap_or("?")))
                        .collect::<Result<_, _>>()?,
                );
            }
            let p = game
                .permanent_mut(src)
                .ok_or("the source isn't among the payer's permanents")?;
            p.abilities = vec![ab];
            Ok(Subject {
                game,
                card: None,
                source: Some(src),
                payer,
                costs,
            })
        }
        _ => Err("unknown record kind".into()),
    }
}

/// The game `tc` is paid in: "If the total cost includes a mana payment, the player then has
/// a chance to activate mana abilities" (CR 601.2g), so for a cost without mana (reduced to
/// {0}, or its Phyrexian symbols all announced as 2 life) the payer has none. The reference
/// activates them for any cost.
fn paid_in<'a>(game: &'a Game, tc: &TotalCost) -> Cow<'a, Game> {
    let mut game = Cow::Borrowed(game);
    if tc.mana.is_zero() {
        for p in &mut game.to_mut().battlefield {
            if p.controller == tc.payer {
                p.mana_abilities.clear();
            }
        }
    }
    game
}

/// `rec` with each permanent's mana abilities that sacrifice it listed last. The reference
/// goes through a permanent's mana abilities once, in the order listed, but a permanent can
/// be tapped for mana and then sacrificed for more (CR 601.2g: the player activates them in
/// any order), and no other order allows more.
fn sacrifices_last(rec: &J) -> J {
    let mut rec = rec.clone();
    // Where each ability moved: (permanent, its index in the record) to its new index.
    let mut moved: BTreeMap<(u64, u64), usize> = BTreeMap::new();
    let permanents = rec.get_mut("permanents").and_then(J::as_array_mut);
    for p in permanents.into_iter().flatten() {
        let id = p["id"].as_u64().unwrap_or(0);
        let Some(list) = p.get_mut("mana_abilities").and_then(J::as_array_mut) else {
            continue;
        };
        let mut all: Vec<(usize, J)> = std::mem::take(list).into_iter().enumerate().collect();
        all.sort_by_key(|(_, a)| a["sacrifice"].as_bool().unwrap_or(false));
        for (new, (old, a)) in all.into_iter().enumerate() {
            moved.insert((id, old as u64), new);
            list.push(a);
        }
    }
    let activated = rec
        .pointer_mut("/engine/payment/mana_abilities")
        .and_then(J::as_array_mut);
    for a in activated.into_iter().flatten() {
        let key = (a["source"].as_u64(), a["ability"].as_u64());
        if let (Some(o), Some(i)) = key {
            if let Some(new) = moved.get(&(o, i)) {
                a["ability"] = J::from(*new);
            }
        }
    }
    rec
}

/// Compares one record.
pub fn compare(rec: &J) -> Result<Outcome, Failure> {
    let rec = &sacrifices_last(rec);
    let mut out = Outcome::default();
    let subj = subject(rec).map_err(Failure::Error)?;
    let x_raw = rec["x"].as_u64().unwrap_or(0);
    let x = if x_in(&subj.costs) { x_raw } else { 0 };
    let alt = subj
        .card
        .as_ref()
        .is_some_and(|c| !c.alt_costs.is_empty())
        .then_some(0);
    let with_alt = |mut v: Vec<Announcement>| {
        for a in &mut v {
            a.alternative = alt;
        }
        v
    };
    let anns = match announcements(&subj.costs, &rec["phyrexian"], x) {
        Ok(a) => with_alt(a),
        Err(e) => return Err(Failure::Skip(e)),
    };
    let ekeys = match engine_keys(&rec["engine"]["total"]) {
        Ok(k) => k,
        Err(e) => return Err(Failure::Skip(e)),
    };
    // Every total the reference reaches, per announcement.
    let mut reached: Vec<(Announcement, TotalCost)> = Vec::new();
    for a in &anns {
        match subj.all_totals(a) {
            Ok(ts) => {
                for t in ts {
                    reached.push((a.clone(), t));
                }
            }
            Err(CostError::Overflow) => {}
            Err(e) => return Err(Failure::Error(format!("reference cost error: {e:?}"))),
        }
    }
    let rkeys: BTreeSet<Key> = reached.iter().map(|(_, t)| ref_key(t)).collect();
    out.check("total cost");
    let missing: Vec<&Key> = ekeys.iter().filter(|k| !rkeys.contains(k)).collect();
    if !missing.is_empty() {
        out.mismatches.push(Mismatch {
            field: "total cost".into(),
            engine: json!(ekeys.iter().map(Key::text).collect::<Vec<_>>()),
            reference: json!(rkeys.iter().map(Key::text).collect::<Vec<_>>()),
            detail: format!(
                "the engine's {} isn't a total the reference reaches",
                missing
                    .iter()
                    .map(|k| k.text())
                    .collect::<Vec<_>>()
                    .join(", ")
            ),
        });
    }
    // The order of the reductions (CR 601.2f: "the player may apply them in any order";
    // `cost-reduction-order-asked-when-totals-differ`): the total the engine determined, before the
    // ways of paying its hybrid and Phyrexian symbols were announced (118.13a), leaves no
    // more to pay, paid the cheapest way, than the cheapest total the reference
    // reaches over every announcement and order.
    if missing.is_empty() {
        order_check(rec, &rkeys, &mut out);
        hybrid_check(rec, &reached, &mut out);
    }
    // Mana value on the stack.
    if let (Some(a), Some(ev)) = (anns.first(), rec["engine"]["mana_value"].as_u64()) {
        if let Some(rv) = subj.mana_value(a) {
            out.check("mana value");
            if rv != ev {
                out.mismatches.push(Mismatch {
                    field: "mana value".into(),
                    engine: json!(ev),
                    reference: json!(rv),
                    detail: format!("mana cost {}, X {x_raw}", rec["spell"]["mana_cost"]),
                });
            }
        }
    }
    // The totals both reach, with the reference's game and total for each.
    let common: Vec<&(Announcement, TotalCost)> = reached
        .iter()
        .filter(|(_, t)| ekeys.contains(&ref_key(t)))
        .collect();
    if !missing.is_empty() || common.is_empty() {
        out.partial
            .push("payment not compared: the totals disagree".into());
        return Ok(finish(rec, out));
    }
    // A construct only the payment depends on (a triggered mana ability, paying life
    // forbidden, mana spent as though it were mana of another color, ...): the total cost,
    // the order of the reductions and the mana value were compared, the payment isn't.
    if let Some(r) = rec["payment_skip"].as_str() {
        out.partial.push(format!("payment not compared: {r}"));
        return Ok(finish(rec, out));
    }
    // Payability.
    let mut payable = false;
    let mut budget = false;
    for (_, t) in &common {
        match can_pay(&paid_in(&subj.game, t), t) {
            Ok(true) => {
                payable = true;
                break;
            }
            Ok(false) => {}
            Err(PayError::Budget) => budget = true,
            Err(e) => return Err(Failure::Error(format!("reference pay error: {e:?}"))),
        }
    }
    let eng = &rec["engine"];
    let pay = &eng["payment"];
    let engine_paid = pay["ok"].as_bool().unwrap_or(false);
    // Resources the reference doesn't model were left out (mana abilities, restricted mana):
    // what the reference can pay the engine can, but not the other way round.
    let omitted: Vec<&str> = rec["omitted"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str())
        .collect();
    let pool_omitted = omitted.iter().any(|o| o.contains("in the pool"));
    // The reference may find a payment the engine doesn't plan, with a card that a mana
    // ability puts into the graveyard (`costs_export.rs`, `Tags::widened`): only the other
    // direction is compared.
    let widened = rec["graveyard_widened"].as_bool().unwrap_or(false);
    // Paid in part otherwise than with mana (an activation's "tap an untapped creature
    // rather than pay that mana"): not modeled.
    let otherwise_ability =
        rec["kind"] == "activate" && pay["otherwise"].as_array().is_some_and(|v| !v.is_empty());
    let declined = pay["error"].as_str() == Some("declined mana abilities");
    if !payable && budget {
        out.partial
            .push("payability: reference search budget".into());
    } else {
        if let Some(cp) = eng["can_pay"].as_bool() {
            // The engine's check is optimistic by design (it may count a permanent both
            // for mana and for improvise, and a casting it can't complete is reversed,
            // CR 734.1): only a payable cost it calls unpayable disagrees.
            out.check("payable");
            if !cp && payable && widened {
                out.partial
                    .push("payable: graveyard-exile candidates widened".into());
            } else if !cp && payable {
                out.mismatches.push(Mismatch {
                    field: "payable".into(),
                    engine: json!(cp),
                    reference: json!(payable),
                    detail: format!(
                        "the engine's payability check; total {}",
                        ekeys.iter().map(Key::text).collect::<Vec<_>>().join(" | ")
                    ),
                });
            } else if cp && !payable && omitted.is_empty() {
                out.partial.push(
                    "payable: the engine's optimistic check says yes, the cost isn't payable"
                        .into(),
                );
            }
        }
        if !pay.is_null() {
            out.check("paid");
            if engine_paid && !payable && otherwise_ability {
                out.partial
                    .push("paid: in part otherwise than with mana (activation)".into());
            } else if !engine_paid && payable && declined {
                out.partial.push(
                    "paid: the player declined to activate mana abilities (casting if able)".into(),
                );
            } else if !engine_paid && payable && widened {
                out.partial
                    .push("paid: graveyard-exile candidates widened".into());
            } else if engine_paid && !payable && !omitted.is_empty() {
                out.partial
                    .push("paid: resources the reference doesn't model may have paid".into());
            } else if engine_paid && !payable {
                out.mismatches.push(Mismatch {
                    field: "paid".into(),
                    engine: json!("paid"),
                    reference: json!("unpayable"),
                    detail: String::new(),
                });
            } else if !engine_paid && payable {
                // The player's own choices (convoke, improvise, delve: what to tap or
                // exile) may have left the rest unpayable: the engine then reverses the
                // casting (CR 734.1). With those choices kept, is the rest payable?
                let mut rest = false;
                for (_, t) in &common {
                    if payable_with_choices(&paid_in(&subj.game, t), t, pay) {
                        rest = true;
                        break;
                    }
                }
                if rest {
                    out.mismatches.push(Mismatch {
                        field: "paid".into(),
                        engine: json!(format!("failed: {}", pay["error"].as_str().unwrap_or(""))),
                        reference: json!(
                            "payable (with the engine's convoke, improvise and delve choices)"
                        ),
                        detail: String::new(),
                    });
                } else {
                    out.partial.push(
                        "paid: the player's convoke, improvise or delve choices left the cost unpayable"
                            .into(),
                    );
                }
            }
        }
    }
    // The greatest X offered (CR 601.2b; `default-numbers`: the values offered stop only
    // where the cost can't be paid, or the targets, prohibitions or text rule X out).
    x_next_check(rec, &mut out)?;
    // The payment replay.
    if engine_paid && payable {
        if pay["unknown_mana_ability"].as_bool().unwrap_or(false) {
            out.partial
                .push("replay: a mana ability the export didn't list was activated".into());
        } else if rec["kind"] == "activate"
            && pay["otherwise"].as_array().is_some_and(|v| !v.is_empty())
        {
            out.partial
                .push("replay: paid otherwise than with mana (activation)".into());
        } else {
            out.check("payment replay");
            let mut last = String::new();
            let mut ok = false;
            let mut over = false;
            for (_, t) in &common {
                match replay(&paid_in(&subj.game, t), t, pay, rec) {
                    Ok(()) => {
                        ok = true;
                        break;
                    }
                    Err(ReplayFail::Budget) => over = true,
                    Err(ReplayFail::No(e)) => last = e,
                }
            }
            if !ok && pool_omitted {
                out.uncheck("payment replay");
                out.partial
                    .push("replay: restricted mana in the pool isn't modeled".into());
            } else if !ok {
                if over && last.is_empty() {
                    out.uncheck("payment replay");
                    out.partial.push("replay: backtracking budget".into());
                } else {
                    out.mismatches.push(Mismatch {
                        field: "payment replay".into(),
                        engine: payment_summary(pay),
                        reference: json!("no legal payment matches"),
                        detail: last,
                    });
                }
            }
        }
    }
    Ok(finish(rec, out))
}

/// The cheapest order of the reductions (see `compare`).
/// `rkeys`: the reference's totals with the Phyrexian symbols paid as announced and every
/// half of the hybrid ones, over every order. (The engine's total, too, was reduced with the
/// Phyrexian symbols as announced, CR 601.2b, 601.2f, and has each still to be paid.)
fn order_check(rec: &J, rkeys: &BTreeSet<Key>, out: &mut Outcome) {
    let open = &rec["engine"]["total_open"];
    if open.is_null() {
        out.partial
            .push("order of reductions: total before the announcements not recorded".into());
        return;
    }
    let Ok(ekeys) = engine_keys(open) else {
        out.partial
            .push("order of reductions: too many ways to pay the engine's total".into());
        return;
    };
    if ekeys.iter().chain(rkeys).any(|k| k.unpayable) {
        return;
    }
    // The engine's total is recorded before a minimum total cost (Trinisphere) applies: the
    // minimum counts the mana of the ways the symbols are paid (CR 601.2b).
    let minimum = rec["minimum"].as_u64().unwrap_or(0);
    let (Some(e), Some(r)) = (
        ekeys.iter().min_by_key(|k| left_to_pay(k, minimum)),
        rkeys.iter().min_by_key(|k| left_to_pay(k, 0)),
    ) else {
        return;
    };
    out.check("order of reductions");
    if left_to_pay(e, minimum) > left_to_pay(r, 0) {
        out.mismatches.push(Mismatch {
            field: "total cost: order of reductions".into(),
            engine: json!(ekeys.iter().map(Key::text).collect::<Vec<_>>()),
            reference: json!(rkeys.iter().map(Key::text).collect::<Vec<_>>()),
            detail: format!(
                "the engine's total, paid the cheapest way, leaves {} ({} mana, {} life); an order of the reductions leaves {} ({} mana, {} life)",
                e.text(),
                mana_of(e),
                e.life,
                r.text(),
                mana_of(r),
                r.life
            ),
        });
    }
}

/// The mana a total leaves to pay.
fn mana_of(k: &Key) -> u64 {
    k.generic
        .saturating_add(k.snow)
        .saturating_add(k.colorless)
        .saturating_add(k.colored.iter().sum::<u64>())
}

/// What a total leaves to pay, its mana raised to `minimum`, in halves of a mana: the 2 life
/// paid for a Phyrexian symbol count as the one mana they replace, as in the engine's order of
/// the totals (`activation_costs::mana_amount`). With {R/W}{W/P} and a reduction by {W}, {R}
/// and {W/P} are as cheap.
fn left_to_pay(k: &Key, minimum: u64) -> u64 {
    let mana = mana_of(k).max(minimum);
    mana.saturating_mul(2).saturating_add(k.life)
}

/// The field of the disagreements `hybrid_check` finds.
pub(crate) const HYBRID_FIELD: &str = "total cost: hybrid halves offered";

/// For each announcement of the halves of a cost's hybrid symbols, the cheapest totals the
/// reference reaches (the orders of the reductions can tie).
type ByHalves = BTreeMap<Vec<String>, BTreeSet<Key>>;

fn cheapest_by_halves(reached: &[(Announcement, TotalCost)]) -> ByHalves {
    let mut all: ByHalves = BTreeMap::new();
    for (a, t) in reached {
        let halves = a.hybrid.iter().map(half_name).collect();
        all.entry(halves).or_default().insert(ref_key(t));
    }
    for keys in all.values_mut() {
        let least = keys.iter().map(mana_of).min();
        keys.retain(|k| Some(mana_of(k)) == least);
    }
    all
}

/// A half as it's printed: "U", "2".
fn half_name(h: &HybridHalf) -> String {
    match h {
        HybridHalf::Color(c) => model::type_letter(ManaType::Color(*c)).to_string(),
        HybridHalf::Colorless => "C".into(),
        HybridHalf::Generic(n) => n.to_string(),
    }
}

/// The totals the engine leaves the player to choose from: its totals before the ways of
/// paying the hybrid symbols are announced, each way, raised to a minimum total cost
/// (Trinisphere; recorded before it applies). `Err`: why it can't be told.
fn engine_offers(rec: &J) -> Result<BTreeSet<Key>, String> {
    let open = rec["engine"]["totals_open"].as_array();
    let Some(open) = open.filter(|v| !v.is_empty()) else {
        return Err("totals before the announcements not recorded".into());
    };
    let minimum = rec["minimum"].as_u64().unwrap_or(0);
    let mut keys = BTreeSet::new();
    for t in open {
        keys.extend(engine_keys(t)?);
    }
    Ok(keys
        .into_iter()
        .map(|mut k| {
            k.generic += minimum.saturating_sub(mana_of(&k));
            k
        })
        .collect())
}

/// Every total a legal announcement of the hybrid halves leads to is offered (CR 601.2b:
/// "the player announces the nonhybrid equivalent cost they intend to pay", before the
/// total cost is determined, 601.2f).
fn hybrid_check(rec: &J, reached: &[(Announcement, TotalCost)], out: &mut Outcome) {
    if reached.iter().all(|(a, _)| a.hybrid.is_empty()) {
        return;
    }
    // Phyrexian symbols too (no printed card's cost has both; the engine's tests make such
    // costs up): the ways to pay them are in the engine's total and the announcements alike.
    // Only a reduction by mana symbols may take one of them
    // (`phyrexian-symbol-colored-reduction`), which would mix the two readings.
    let mut effects = rec["effects"].as_array().into_iter().flatten();
    if reached.iter().any(|(a, _)| !a.phyrexian.is_empty())
        && effects.any(|e| e["kind"] == "reduce_mana")
    {
        out.partial
            .push("hybrid halves offered: a colored reduction and Phyrexian symbols too".into());
        return;
    }
    let offers = match engine_offers(rec) {
        Ok(o) => o,
        Err(e) => {
            out.partial.push(format!("hybrid halves offered: {e}"));
            return;
        }
    };
    out.check("hybrid halves offered");
    let by_halves = cheapest_by_halves(reached);
    let missing: Vec<String> = by_halves
        .iter()
        .filter(|(_, keys)| keys.is_disjoint(&offers))
        .map(|(halves, keys)| {
            let totals: Vec<String> = keys.iter().map(Key::text).collect();
            format!("{{{}}} -> {}", halves.join("}{"), totals.join(" | "))
        })
        .collect();
    if !missing.is_empty() {
        out.mismatches.push(Mismatch {
            field: HYBRID_FIELD.into(),
            engine: json!(offers.iter().map(Key::text).collect::<Vec<_>>()),
            reference: json!(by_halves
                .values()
                .flatten()
                .map(Key::text)
                .collect::<BTreeSet<_>>()),
            detail: format!("not offered: {}", missing.join("; ")),
        });
    }
}

/// X one more than the greatest the engine offered (`engine.x_next`, recorded with the
/// cost changes of its total cost): when the reference can pay its total cost, nothing but
/// its cost may have ruled it out (the engine's own check of the targets, prohibitions and
/// the text's bounds says whether something else did).
fn x_next_check(rec: &J, out: &mut Outcome) -> Result<(), Failure> {
    let eng = &rec["engine"];
    if eng["x_offered"].is_null() {
        return Ok(());
    }
    let next = &eng["x_next"];
    if next.is_null() {
        out.partial.push("X offered: X + 1 not recorded".into());
        return Ok(());
    }
    if let Some(e) = next["skip"].as_str() {
        out.partial
            .push(format!("X offered: a cost change at X + 1: {e}"));
        return Ok(());
    }
    if rec["x_in_parts"].as_bool().unwrap_or(true) {
        out.partial
            .push("X offered: X in a cost part other than mana".into());
        return Ok(());
    }
    if rec["graveyard_widened"].as_bool().unwrap_or(false) {
        out.partial
            .push("X offered: graveyard-exile candidates widened".into());
        return Ok(());
    }
    let n = next["x"].as_u64().unwrap_or(0);
    let mut r = rec.clone();
    r["x"] = json!(n);
    r["effects"] = next["effects"].clone();
    r["minimum"] = next["minimum"].clone();
    // The ways to pay its Phyrexian symbols would be announced for it (CR 601.2b): any.
    for w in r["phyrexian"].as_array_mut().into_iter().flatten() {
        w["way"] = json!("auto");
    }
    let mut x_paid = match x_payable(&r, n)? {
        XPayable::NoX => return Ok(()),
        XPayable::Unknown(e) => {
            out.partial.push(format!("X offered: {e}"));
            return Ok(());
        }
        XPayable::Known(ok) => ok,
    };
    // The cost changes recorded suppose the targets that make it cheapest, which no single
    // choice of targets may do ({1} less for each target and {1} more for each beyond the
    // first). When the engine found no choice that can be paid for, every one is recorded:
    // X + 1 is payable if one of them is.
    // (None at all, where the engine's own check finds targets, is an engine that didn't look.)
    let tried = next["by_targets"].as_array().filter(|t| !t.is_empty());
    let mut with_targets = "";
    if let (true, Some(tried)) = (x_paid, tried) {
        x_paid = false;
        for t in tried {
            if let Some(e) = t["skip"].as_str() {
                out.partial
                    .push(format!("X offered: a cost change at X + 1: {e}"));
                return Ok(());
            }
            r["effects"] = t["effects"].clone();
            r["minimum"] = t["minimum"].clone();
            match x_payable(&r, n)? {
                XPayable::Known(false) | XPayable::NoX => {}
                XPayable::Known(true) => x_paid = true,
                XPayable::Unknown(e) => {
                    out.partial.push(format!("X offered: {e}"));
                    return Ok(());
                }
            }
        }
        with_targets = " with some targets";
    }
    out.check("greatest X offered");
    if x_paid {
        if next["other_ok"].as_bool().unwrap_or(false) {
            let max = eng["x_offered"][1].as_i64().unwrap_or(0);
            let own = |ok: bool| if ok { "payable" } else { "unpayable" };
            let cost_payable = next["cost_payable"].as_bool().unwrap_or(false);
            out.mismatches.push(Mismatch {
                field: "greatest X offered".into(),
                engine: json!(max),
                reference: json!(format!("X = {n} is payable too{with_targets}")),
                detail: format!(
                    "the engine's own check of X = {n}'s cost: {}",
                    own(cost_payable && tried.is_none())
                ),
            });
        } else {
            out.uncheck("greatest X offered");
            out.partial.push(
                "X offered: X + 1 payable, ruled out by the targets, a prohibition or the text"
                    .into(),
            );
        }
    }
    Ok(())
}

/// Whether the reference can pay the total cost of a record with X = `n` ([`x_payable`]).
enum XPayable {
    /// Its cost has no X.
    NoX,
    /// It can't tell, and why.
    Unknown(String),
    Known(bool),
}

/// Whether the reference can pay one of the total costs of `r`, whose X is `n`, with the
/// payer's resources, however its symbols are paid.
fn x_payable(r: &J, n: u64) -> Result<XPayable, Failure> {
    let subj = subject(r).map_err(Failure::Error)?;
    if !x_in(&subj.costs) {
        return Ok(XPayable::NoX);
    }
    let alt = subj
        .card
        .as_ref()
        .is_some_and(|c| !c.alt_costs.is_empty())
        .then_some(0);
    let anns = match announcements(&subj.costs, &r["phyrexian"], n) {
        Ok(v) => v,
        Err(e) => return Ok(XPayable::Unknown(e)),
    };
    let mut budget = false;
    for mut a in anns {
        a.alternative = alt;
        let Ok(ts) = subj.all_totals(&a) else {
            continue;
        };
        for t in ts {
            match can_pay(&paid_in(&subj.game, &t), &t) {
                Ok(true) => return Ok(XPayable::Known(true)),
                Ok(false) => {}
                Err(PayError::Budget) => budget = true,
                Err(e) => return Err(Failure::Error(format!("reference pay error: {e:?}"))),
            }
        }
    }
    Ok(if budget {
        XPayable::Unknown("reference search budget".into())
    } else {
        XPayable::Known(false)
    })
}

fn finish(rec: &J, mut out: Outcome) -> Outcome {
    let ms = std::mem::take(&mut out.mismatches);
    for m in ms {
        match known::reading(rec, &m) {
            Some(r) => out.known.push((m, r)),
            None => out.mismatches.push(m),
        }
    }
    out
}

fn payment_summary(pay: &J) -> J {
    json!({
        "mana_abilities": pay["mana_abilities"],
        "otherwise": pay["otherwise"],
        "spent": pay["spent"],
        "gone": pay["permanents_gone"],
        "tapped": pay["newly_tapped"],
        "hand_gone": pay["hand_gone"],
        "graveyard_gone": pay["graveyard_gone"],
        "fed_gone": pay["fed_gone"],
        "life_lost": pay["life_lost"],
        "pool_after": pay["pool_after"],
    })
}

enum ReplayFail {
    No(String),
    Budget,
}

fn ids(v: &J) -> BTreeSet<u32> {
    v.as_array()
        .into_iter()
        .flatten()
        .filter_map(|x| x.as_u64().map(|n| n as u32))
        .collect()
}

fn type_list(v: &J) -> Vec<String> {
    let mut out: Vec<String> = v
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|x| x.as_str().map(String::from))
        .collect();
    out.sort();
    out
}

/// The engine's payment, as sets the reference's decisions are checked against.
struct EnginePay {
    /// (source, ability) → the outputs made, one per activation (sorted types).
    activations: BTreeMap<(u32, usize), Vec<Vec<String>>>,
    otherwise: BTreeSet<u32>,
    objects: BTreeSet<u32>,
    gone: BTreeSet<u32>,
    tapped: BTreeSet<u32>,
    hand_gone: BTreeSet<u32>,
    graveyard_gone: BTreeSet<u32>,
    /// Permanents and cards in hand the payment put into the graveyard and then exiled from
    /// there.
    fed_gone: BTreeSet<u32>,
    spent: Vec<String>,
    spent_set: BTreeSet<String>,
    life_lost: i64,
    pool_after: Vec<String>,
}

fn engine_pay(pay: &J) -> EnginePay {
    let mut activations: BTreeMap<(u32, usize), Vec<Vec<String>>> = BTreeMap::new();
    for a in pay["mana_abilities"].as_array().into_iter().flatten() {
        activations
            .entry((
                a["source"].as_u64().unwrap_or(0) as u32,
                a["ability"].as_u64().unwrap_or(0) as usize,
            ))
            .or_default()
            .push(type_list(&a["produced"]));
    }
    let gone = ids(&pay["permanents_gone"]);
    let tapped = ids(&pay["newly_tapped"]);
    let hand_gone = ids(&pay["hand_gone"]);
    let graveyard_gone = ids(&pay["graveyard_gone"]);
    let mut objects = BTreeSet::new();
    for s in [
        &gone,
        &tapped,
        &hand_gone,
        &graveyard_gone,
        &ids(&pay["untapped"]),
    ] {
        objects.extend(s.iter().copied());
    }
    let spent = type_list(&pay["spent"]);
    EnginePay {
        activations,
        otherwise: ids(&pay["otherwise"]),
        objects,
        gone,
        tapped,
        hand_gone,
        graveyard_gone,
        fed_gone: ids(&pay["fed_gone"]),
        spent_set: spent.iter().cloned().collect(),
        spent,
        life_lost: pay["life_lost"].as_i64().unwrap_or(0),
        pool_after: type_list(&pay["pool_after"]),
    }
}

fn sorted_types(v: &[ManaType]) -> Vec<String> {
    let mut o: Vec<String> = v
        .iter()
        .map(|t| model::type_letter(*t).to_string())
        .collect();
    o.sort();
    o
}

/// The options of a decision consistent with the engine's payment, in the order tried.
fn consistent(d: &Decision, e: &EnginePay) -> Vec<Choice> {
    let mut out = Vec::new();
    match &d.kind {
        DecisionKind::ManaAbility { source, ability } => {
            let made = e.activations.get(&(source.0, *ability));
            for o in &d.options {
                match o {
                    Choice::ActivateManaAbility { output, .. } => {
                        if made.is_some_and(|m| m.contains(&sorted_types(output))) {
                            out.push(o.clone());
                        }
                    }
                    Choice::SkipManaAbility => {}
                    _ => {}
                }
            }
            if d.options.contains(&Choice::SkipManaAbility) {
                out.push(Choice::SkipManaAbility);
            }
        }
        DecisionKind::Convoke { creature } | DecisionKind::Improvise { artifact: creature } => {
            let used = e.otherwise.contains(&creature.0);
            for o in &d.options {
                let skip = matches!(o, Choice::SkipConvoke | Choice::SkipImprovise);
                if skip != used {
                    out.push(o.clone());
                }
            }
        }
        DecisionKind::Delve { card } => {
            let used = e.graveyard_gone.contains(&card.0) || e.fed_gone.contains(&card.0);
            for o in &d.options {
                if matches!(o, Choice::Delve(_)) == used || used {
                    out.push(o.clone());
                }
            }
        }
        DecisionKind::ChooseObject { .. } => {
            for o in &d.options {
                if let Choice::Object(id) = o {
                    if e.objects.contains(&id.0) {
                        out.push(o.clone());
                    }
                }
            }
        }
        DecisionKind::SpendMana { .. } => {
            for o in &d.options {
                if let Choice::Spend { unit, .. } = o {
                    if e.spent_set.contains(model::type_letter(unit.ty)) {
                        out.push(o.clone());
                    }
                }
            }
        }
        DecisionKind::ReductionOrder | DecisionKind::ReductionHalf { .. } => {
            out = d.options.clone();
        }
    }
    out
}

/// Whether the reference's completed payment is the engine's.
fn same_payment(game: &Game, shape: &PaymentShape, e: &EnginePay, rec: &J) -> Result<(), String> {
    let mut ref_acts: BTreeMap<(u32, usize), Vec<Vec<String>>> = BTreeMap::new();
    let mut ref_life = shape.life_paid as i64;
    let mut sac_sources = BTreeSet::new();
    let mut tap_sources = BTreeSet::new();
    let mut damage = false;
    for a in &shape.mana_abilities {
        let types: Vec<ManaType> = a.produced.iter().map(|u| u.ty).collect();
        ref_acts
            .entry((a.source.0, a.ability))
            .or_default()
            .push(sorted_types(&types));
        if let Some(ab) = game
            .permanent(a.source)
            .and_then(|p| p.mana_abilities.get(a.ability))
        {
            ref_life += ab.cost.life as i64;
            if ab.cost.sacrifice_self {
                sac_sources.insert(a.source.0);
            }
            if ab.cost.tap {
                tap_sources.insert(a.source.0);
            }
        }
        if rec["permanents"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|p| p["id"].as_u64() == Some(a.source.0 as u64))
            .and_then(|p| p["mana_abilities"].get(a.ability))
            .is_some_and(|m| m["self_damage"].as_bool().unwrap_or(false))
        {
            damage = true;
        }
    }
    for v in ref_acts.values_mut() {
        v.sort();
    }
    let mut eng_acts = e.activations.clone();
    for v in eng_acts.values_mut() {
        v.sort();
    }
    if ref_acts != eng_acts {
        return Err(format!("mana abilities: reference {ref_acts:?}"));
    }
    let spent: Vec<ManaType> = shape.mana_spent.iter().map(|(_, u)| u.ty).collect();
    if sorted_types(&spent) != e.spent {
        return Err(format!("mana spent: reference {:?}", sorted_types(&spent)));
    }
    let left: Vec<ManaType> = shape.mana_left.iter().map(|u| u.ty).collect();
    if sorted_types(&left) != e.pool_after {
        return Err(format!("mana left: reference {:?}", sorted_types(&left)));
    }
    let set = |v: &[ObjId]| v.iter().map(|o| o.0).collect::<BTreeSet<u32>>();
    let mut otherwise = set(&shape.improvised);
    otherwise.extend(shape.convoked.iter().map(|(o, _)| o.0));
    if otherwise != e.otherwise {
        return Err(format!("convoked/improvised: reference {otherwise:?}"));
    }
    let mut gone = set(&shape.sacrificed);
    gone.extend(sac_sources.iter().copied());
    if gone != e.gone {
        return Err(format!("permanents gone: reference {gone:?}"));
    }
    let mut hand = set(&shape.discarded);
    hand.extend(set(&shape.exiled_from_hand));
    if hand != e.hand_gone {
        return Err(format!("cards gone from hand: reference {hand:?}"));
    }
    let mut gy = set(&shape.delved);
    gy.extend(set(&shape.exiled_from_graveyard));
    // A permanent sacrificed or a card discarded, for a mana ability or another part of the
    // cost, and then exiled from the graveyard (it's a new object there).
    let (fed, gy): (BTreeSet<u32>, BTreeSet<u32>) = gy
        .into_iter()
        .partition(|c| gone.contains(c) || hand.contains(c));
    if fed != e.fed_gone {
        return Err(format!(
            "cards put into the graveyard, then gone from it: reference {fed:?}"
        ));
    }
    if gy != e.graveyard_gone {
        return Err(format!("cards gone from graveyard: reference {gy:?}"));
    }
    let mut tapped = set(&shape.tapped);
    tapped.extend(otherwise.iter().copied());
    tapped.extend(tap_sources);
    let tapped: BTreeSet<u32> = tapped.into_iter().filter(|o| !e.gone.contains(o)).collect();
    if tapped != e.tapped {
        return Err(format!("tapped: reference {tapped:?}"));
    }
    if !damage && ref_life != e.life_lost {
        return Err(format!("life: reference {ref_life}"));
    }
    Ok(())
}

/// Whether the total is payable with the engine's convoke, improvise and delve choices
/// kept, everything else as the reference finds it.
fn payable_with_choices(game: &Game, tc: &TotalCost, pay: &J) -> bool {
    let e = engine_pay(pay);
    let mut policy = Policy::Callback(Box::new(move |d: &Decision| {
        let want = match &d.kind {
            DecisionKind::Convoke { creature } | DecisionKind::Improvise { artifact: creature } => {
                Some(e.otherwise.contains(&creature.0))
            }
            DecisionKind::Delve { card } => {
                Some(e.graveyard_gone.contains(&card.0) || e.fed_gone.contains(&card.0))
            }
            _ => None,
        };
        let want = want?;
        Some(
            d.options
                .iter()
                .find(|o| {
                    matches!(
                        o,
                        Choice::Convoke { .. } | Choice::Improvise { .. } | Choice::Delve(_)
                    ) == want
                })
                .cloned()
                .unwrap_or(Choice::Object(ObjId(u32::MAX))),
        )
    }));
    let e = engine_pay(pay);
    // (A decision with one option isn't asked: the payment must still match.)
    match mtg_costs_ref::pay(game, tc, &mut policy) {
        Ok(p) => {
            let mut used: BTreeSet<u32> = p.shape.improvised.iter().map(|o| o.0).collect();
            used.extend(p.shape.convoked.iter().map(|(o, _)| o.0));
            let delved: BTreeSet<u32> = p.shape.delved.iter().map(|o| o.0).collect();
            let mut exiled = e.graveyard_gone.clone();
            exiled.extend(e.fed_gone.iter().copied());
            used == e.otherwise
                && delved.is_subset(&exiled)
                && (tc
                    .other
                    .iter()
                    .any(|c| matches!(c, NonManaCost::ExileFromGraveyard { .. }))
                    || delved == exiled)
        }
        Err(_) => false,
    }
}

/// Replays the engine's payment through the reference's decisions, backtracking over the
/// choices the engine's record doesn't pin down.
fn replay(game: &Game, tc: &TotalCost, pay: &J, rec: &J) -> Result<(), ReplayFail> {
    let e = engine_pay(pay);
    // The choice taken at each asked decision (index into its consistent options), and
    // how many consistent options it had.
    let mut forced: Vec<usize> = Vec::new();
    let mut last_err: String;
    for _run in 0..REPLAY_RUNS {
        let mut taken: Vec<(usize, usize)> = Vec::new();
        let mut asked: Vec<Choice> = Vec::new();
        let mut dead = false;
        let result = {
            let forced = &forced;
            let taken = &mut taken;
            let asked = &mut asked;
            let dead = &mut dead;
            let e = &e;
            let mut policy = Policy::Callback(Box::new(move |d: &Decision| {
                let k = taken.len();
                let opts = consistent(d, e);
                if opts.is_empty() {
                    *dead = true;
                    // Not an option: the payment stops here.
                    return Some(Choice::Object(ObjId(u32::MAX)));
                }
                let i = forced.get(k).copied().unwrap_or(0).min(opts.len() - 1);
                taken.push((i, opts.len()));
                asked.push(opts[i].clone());
                Some(opts[i].clone())
            }));
            mtg_costs_ref::pay(game, tc, &mut policy)
        };
        match result {
            Ok(p) => match same_payment(game, &p.shape, &e, rec) {
                Ok(()) => {
                    // The same answers as a script must give the same payment.
                    let mut s = Policy::Scripted(asked.into_iter().collect::<VecDeque<_>>());
                    return match mtg_costs_ref::pay(game, tc, &mut s) {
                        Ok(p2) if p2.shape == p.shape => Ok(()),
                        _ => Err(ReplayFail::No("the scripted replay differs".into())),
                    };
                }
                Err(m) => last_err = m,
            },
            Err(PayError::Budget) => return Err(ReplayFail::Budget),
            Err(PayError::Illegal(ic)) if dead => {
                last_err = format!("no option matches the engine at {:?}", ic.decision.kind);
            }
            Err(err) => last_err = format!("{err:?}"),
        }
        // Backtrack: the last decision with an untried option.
        loop {
            match taken.pop() {
                None => return Err(ReplayFail::No(last_err)),
                Some((i, n)) if i + 1 < n => {
                    forced = taken.iter().map(|(i, _)| *i).collect();
                    forced.push(i + 1);
                    break;
                }
                Some(_) => {}
            }
        }
    }
    Err(ReplayFail::Budget)
}

// ---------------------------------------------------------------------------
// Tallies and the command line
// ---------------------------------------------------------------------------

pub fn board(rec: &J) -> String {
    let name = rec["spell"]["name"]
        .as_str()
        .or(rec["source_name"].as_str())
        .unwrap_or("?");
    let perms: Vec<String> = rec["permanents"]
        .as_array()
        .into_iter()
        .flatten()
        .map(|p| format!("{}={}", p["id"], p["name"].as_str().unwrap_or("")))
        .collect();
    format!("{name}; payer's permanents: {}", perms.join(", "))
}

pub fn describe(label: &str, rec: &J, outcome: &Outcome) -> String {
    let mut s = format!("=== {label} ({})\n", rec["kind"].as_str().unwrap_or("?"));
    for m in &outcome.mismatches {
        s.push_str(&format!(
            "  {}: engine {} | reference {}\n    {}\n",
            m.field, m.engine, m.reference, m.detail
        ));
    }
    s.push_str(&format!("  {}\n", board(rec)));
    s
}

#[derive(Default)]
pub struct Tally {
    pub compared: BTreeMap<String, usize>,
    pub checks: usize,
    pub by_kind: BTreeMap<String, usize>,
    pub agreed: usize,
    pub disagreed: usize,
    pub skipped: BTreeMap<String, usize>,
    pub partial: BTreeMap<String, usize>,
    pub errors: BTreeMap<String, usize>,
    pub groups: BTreeMap<String, (usize, String)>,
    pub reports: Vec<String>,
    pub readings: BTreeMap<String, usize>,
    pub known_reports: Vec<String>,
}

impl Tally {
    pub fn skip(&mut self, kind: &str, reason: &str) {
        *self.skipped.entry(format!("{kind}: {reason}")).or_default() += 1;
    }

    pub fn error(&mut self, what: &str) {
        *self
            .errors
            .entry(what.chars().take(160).collect())
            .or_default() += 1;
    }

    pub fn record(&mut self, label: &str, rec: &J, opts: &Opts) {
        let kind = rec["kind"].as_str().unwrap_or("?").to_string();
        if let Some(r) = rec["skip"].as_str() {
            if r == mtg_engine::costs_export::EXPORT_PANICKED {
                self.error(&format!("{kind}: {r} ({label})"));
            } else {
                self.skip(&kind, r);
            }
            return;
        }
        if rec["engine"]["payment"].is_null() {
            self.skip(&kind, "the casting or activation ended before its payment");
            return;
        }
        match compare(rec) {
            Err(Failure::Skip(r)) => self.skip(&kind, &r),
            Err(Failure::Error(e)) => {
                self.error(&format!("{kind}: {e}"));
                if let Some(dir) = &opts.dump {
                    dump(dir, &format!("error_{label}"), rec);
                }
            }
            Ok(out) => {
                *self.compared.entry(kind.clone()).or_default() += 1;
                self.checks += out.checks;
                for (k, v) in &out.by_kind {
                    *self.by_kind.entry(k.to_string()).or_default() += v;
                }
                for p in &out.partial {
                    *self.partial.entry(format!("{kind}: {p}")).or_default() += 1;
                }
                let mut ids: Vec<&str> = out.known.iter().map(|(_, r)| *r).collect();
                ids.sort();
                ids.dedup();
                for r in ids {
                    *self.readings.entry(r.to_string()).or_default() += 1;
                }
                if opts.show_known {
                    for (m, r) in &out.known {
                        self.known_reports.push(format!(
                            "=== {label}\n  {}: engine {} | reference {}\n    {}\n    explained by: {r}\n  {}",
                            m.field, m.engine, m.reference, m.detail, board(rec)
                        ));
                    }
                }
                if out.mismatches.is_empty() {
                    self.agreed += 1;
                    return;
                }
                self.disagreed += 1;
                let mut fields: Vec<String> =
                    out.mismatches.iter().map(|m| m.field.clone()).collect();
                fields.sort();
                fields.dedup();
                let key = format!("{kind}: {}", fields.join("; "));
                let e = self.groups.entry(key).or_insert((0, label.to_string()));
                e.0 += 1;
                if let Some(dir) = &opts.dump {
                    dump(dir, label, rec);
                }
                if self.reports.len() < opts.show {
                    self.reports.push(describe(label, rec, &out));
                }
            }
        }
    }

    pub fn merge(&mut self, o: Tally) {
        for (k, v) in o.compared {
            *self.compared.entry(k).or_default() += v;
        }
        self.checks += o.checks;
        for (k, v) in o.by_kind {
            *self.by_kind.entry(k).or_default() += v;
        }
        self.agreed += o.agreed;
        self.disagreed += o.disagreed;
        for (k, v) in o.skipped {
            *self.skipped.entry(k).or_default() += v;
        }
        for (k, v) in o.partial {
            *self.partial.entry(k).or_default() += v;
        }
        for (k, v) in o.errors {
            *self.errors.entry(k).or_default() += v;
        }
        for (k, v) in o.readings {
            *self.readings.entry(k).or_default() += v;
        }
        for (k, (n, l)) in o.groups {
            let e = self.groups.entry(k).or_insert((0, l));
            e.0 += n;
        }
        self.reports.extend(o.reports);
        self.known_reports.extend(o.known_reports);
    }

    pub fn total_compared(&self) -> usize {
        self.compared.values().sum()
    }

    pub fn print(&self, what: &str, quiet: bool) {
        if !quiet {
            for r in &self.reports {
                println!("{r}");
            }
        }
        for r in &self.known_reports {
            println!("{r}");
        }
        println!("## {what}");
        println!(
            "compared {} records ({}; {} checks): {} agree, {} disagree",
            self.total_compared(),
            self.compared
                .iter()
                .map(|(k, v)| format!("{k} {v}"))
                .collect::<Vec<_>>()
                .join(", "),
            self.checks,
            self.agreed,
            self.disagreed
        );
        println!(
            "checks by kind: {}",
            self.by_kind
                .iter()
                .map(|(k, v)| format!("{k} {v}"))
                .collect::<Vec<_>>()
                .join(", ")
        );
        if !self.readings.is_empty() {
            println!("records with disagreements explained by registered readings:");
            for (k, v) in &self.readings {
                println!("  {v:>6}  {k}");
            }
        }
        let skipped: usize = self.skipped.values().sum();
        println!("skipped {skipped}:");
        let mut sk: Vec<_> = self.skipped.iter().collect();
        sk.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
        for (k, v) in sk {
            println!("  {v:>6}  {k}");
        }
        if !self.partial.is_empty() {
            println!("checks not made within compared records:");
            for (k, v) in &self.partial {
                println!("  {v:>6}  {k}");
            }
        }
        if !self.errors.is_empty() {
            println!("errors:");
            for (k, v) in &self.errors {
                println!("  {v:>6}  {k}");
            }
        }
        if !self.groups.is_empty() {
            println!("disagreements by kind ({}):", self.groups.len());
            let mut gs: Vec<_> = self.groups.iter().collect();
            gs.sort_by(|a, b| b.1 .0.cmp(&a.1 .0).then(a.0.cmp(b.0)));
            for (k, (n, l)) in gs {
                println!("  {n:>6}  {k}   [e.g. {l}]");
            }
        }
    }
}

fn sanitize(label: &str) -> String {
    label
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { '_' })
        .take(150)
        .collect()
}

fn dump(dir: &str, label: &str, rec: &J) {
    let _ = std::fs::create_dir_all(dir);
    let file = format!("{}/{}.json", dir, sanitize(label));
    let _ = std::fs::write(
        file,
        serde_json::to_string_pretty(&json!({"label": label, "record": rec})).unwrap_or_default(),
    );
}

#[derive(Clone)]
pub struct Opts {
    pub show: usize,
    pub dump: Option<String>,
    pub quiet: bool,
    pub show_known: bool,
}

fn arg<'a>(args: &'a [String], name: &str) -> Option<&'a str> {
    args.iter()
        .position(|a| a == name)
        .and_then(|i| args.get(i + 1))
        .map(String::as_str)
}

pub fn snapshots(dir: &str, opts: &Opts) -> Tally {
    snapshots_with(dir, opts, &|t, label, v, opts| t.record(label, v, opts))
}

/// [`snapshots`], comparing each record with `record`. A record whose comparison panics is
/// an error of the run (dumped as `panic_<label>.json`), and the run goes on (as the other
/// harnesses do, `record_guard`).
pub(crate) fn snapshots_with(
    dir: &str,
    opts: &Opts,
    record: &dyn Fn(&mut Tally, &str, &J, &Opts),
) -> Tally {
    let mut t = Tally::default();
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .map(|d| d.filter_map(|e| e.ok()).map(|e| e.path()).collect())
        .unwrap_or_default();
    files.sort();
    for f in files {
        let Ok(text) = std::fs::read_to_string(&f) else {
            continue;
        };
        for line in text.lines() {
            let Ok(v) = serde_json::from_str::<J>(line) else {
                t.error("unreadable line");
                continue;
            };
            let test = v["test"].as_str().unwrap_or("?").to_string();
            if test.starts_with("costs_diff::") {
                continue;
            }
            let label = format!("{test} #{}", v["index"]);
            if let Err(m) = crate::record_guard::catch(|| record(&mut t, &label, &v, opts)) {
                t.error(&format!("comparison panicked ({label}): {m}"));
                if let Some(dir) = &opts.dump {
                    dump(dir, &format!("panic_{label}"), &v);
                }
            }
        }
    }
    t
}

pub fn run(args: &[String]) {
    let opts = Opts {
        show: arg(args, "--show")
            .and_then(|s| s.parse().ok())
            .unwrap_or(20),
        dump: arg(args, "--dump").map(String::from),
        quiet: args.iter().any(|a| a == "--quiet"),
        show_known: args.iter().any(|a| a == "--show-known"),
    };
    let mut any = false;
    let mut failed = false;
    let mut report = |t: Tally, what: &str| {
        t.print(what, opts.quiet);
        failed |= t.disagreed > 0 || !t.errors.is_empty();
    };
    if let Some(dir) = arg(args, "--snapshots") {
        any = true;
        report(snapshots(dir, &opts), "(a) engine tests");
    }
    if args.iter().any(|a| a == "--scenarios") {
        any = true;
        report(scenarios::run(&opts), "(b) reference scenarios");
    }
    if let Some(n) = arg(args, "--games").and_then(|s| s.parse::<u64>().ok()) {
        any = true;
        let seed = arg(args, "--seed")
            .and_then(|s| s.parse().ok())
            .unwrap_or(1);
        let jobs = arg(args, "--jobs")
            .and_then(|s| s.parse().ok())
            .unwrap_or(2);
        let turns = arg(args, "--turns")
            .and_then(|s| s.parse().ok())
            .unwrap_or(14);
        let limit = crate::game_guard::limit_from_args(args);
        let start = std::time::Instant::now();
        let t = games::run(n, seed, jobs, turns, limit, &opts);
        report(t, "(c) random games");
        println!("time: {:.1} s", start.elapsed().as_secs_f64());
    }
    if let Some(f) = arg(args, "--state") {
        any = true;
        let text = std::fs::read_to_string(f).expect("record file");
        let v: J = serde_json::from_str(&text).expect("JSON");
        let rec = if v.get("record").is_some() {
            v["record"].clone()
        } else {
            v
        };
        let mut t = Tally::default();
        let o = Opts {
            show: 1000,
            dump: None,
            quiet: false,
            show_known: true,
        };
        t.record(f, &rec, &o);
        t.print(f, false);
        failed |= t.disagreed > 0 || !t.errors.is_empty();
    }
    if failed {
        std::process::exit(1);
    }
    if !any {
        eprintln!("usage: mtg-tools costs-diff [--snapshots DIR] [--scenarios] [--games N [--seed S] [--jobs J] [--turns T] [--game-timeout SECS]] [--state FILE] [--show N] [--dump DIR] [--show-known] [--quiet]");
        std::process::exit(2);
    }
}
