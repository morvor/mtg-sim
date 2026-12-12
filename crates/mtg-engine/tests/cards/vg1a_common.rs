//! Helpers for the `vg1a_*` table-driven structure tests (work item verified-gap-1, half
//! A: activated, mana and keyword structures no other test exercised). A table is a list
//! of rows, each naming a real card and a function that sets up a game, uses that card's
//! ability and asserts the result its Oracle text and the CR give; [`run_rows`] runs every
//! row and reports each failing row by its card.

#![allow(dead_code)]

use super::structure_seed_common::supported;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::*;

/// A table row: a card and the check of its ability.
pub type Row = (&'static str, fn());

/// Runs every row (checking first that its card is fully supported) and fails, naming
/// each failing row's card and its message, if any row fails.
pub fn run_rows(rows: &[Row]) {
    let mut failed = Vec::new();
    for (card, f) in rows {
        let r = std::panic::catch_unwind(|| {
            supported(card);
            f()
        });
        if let Err(e) = r {
            let msg = e
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default();
            failed.push(format!("{card}: {msg}"));
        }
    }
    assert!(
        failed.is_empty(),
        "{} of {} rows failed:\n{}",
        failed.len(),
        rows.len(),
        failed.join("\n")
    );
}

/// Puts onto `p`'s battlefield exactly the lands that pay `cost`, written like "2GW"
/// (a number is that much generic mana, paid with Wastes; W/U/B/R/G a basic land of that
/// color; C a Wastes), and returns them.
pub fn pay(t: &mut TestGame, p: PlayerId, cost: &str) -> Vec<ObjectId> {
    let mut out = Vec::new();
    let mut n = String::new();
    let flush = |t: &mut TestGame, n: &mut String, out: &mut Vec<ObjectId>| {
        if !n.is_empty() {
            let k: usize = n.parse().unwrap();
            out.extend(t.lands(p, "Wastes", k));
            n.clear();
        }
    };
    for ch in cost.chars() {
        if ch.is_ascii_digit() {
            n.push(ch);
            continue;
        }
        flush(t, &mut n, &mut out);
        let land = match ch {
            'W' => "Plains",
            'U' => "Island",
            'B' => "Swamp",
            'R' => "Mountain",
            'G' => "Forest",
            'C' => "Wastes",
            _ => panic!("bad cost {cost}"),
        };
        out.push(t.battlefield(p, land));
    }
    flush(t, &mut n, &mut out);
    out
}

/// Whether every one of `ids` is tapped.
pub fn all_tapped(t: &TestGame, ids: &[ObjectId]) -> bool {
    ids.iter().all(|id| t.obj_now(*id).tapped)
}

/// The amount of mana of type `ty` in `p`'s pool.
pub fn pool(t: &TestGame, p: PlayerId, ty: ManaType) -> usize {
    t.g.player(p).mana_pool.count(ty)
}

/// The total amount of mana in `p`'s pool.
pub fn pool_total(t: &TestGame, p: PlayerId) -> usize {
    t.g.player(p).mana_pool.total()
}

/// `p`'s pool as a string of mana symbols in WUBRGC order (e.g. "WWC").
pub fn pool_str(t: &TestGame, p: PlayerId) -> String {
    let mut s = String::new();
    for (ty, c) in [
        (ManaType::W, 'W'),
        (ManaType::U, 'U'),
        (ManaType::B, 'B'),
        (ManaType::R, 'R'),
        (ManaType::G, 'G'),
        (ManaType::C, 'C'),
    ] {
        for _ in 0..pool(t, p, ty) {
            s.push(c);
        }
    }
    s
}

/// Queues `p`'s answer to a "choose mana type" decision among the five colors.
pub fn color(t: &mut TestGame, p: PlayerId, ty: ManaType) {
    let i = [
        ManaType::W,
        ManaType::U,
        ManaType::B,
        ManaType::R,
        ManaType::G,
    ]
    .iter()
    .position(|x| *x == ty)
    .expect("a color");
    t.answer(p, DecisionKind::Option, Answer::Index(i));
}

/// Queues `p`'s answer to a choice among options, by index.
pub fn option(t: &mut TestGame, p: PlayerId, i: usize) {
    t.answer(p, DecisionKind::Option, Answer::Index(i));
}

/// The option lists of the "choose an option" decisions asked of `p` so far.
pub fn options_asked(t: &TestGame, p: PlayerId) -> Vec<Vec<String>> {
    t.asked()
        .into_iter()
        .filter_map(|(q, d)| match d {
            Decision::ChooseOption { options, .. } if q == p => Some(options),
            _ => None,
        })
        .collect()
}

/// Tries to cast a new copy of `name` from `p`'s hand (with `targets`, one per slot),
/// paying with what `p` has; whether it was cast. A failed attempt leaves the card in
/// hand and the queued answers cleared.
pub fn try_cast(t: &mut TestGame, p: PlayerId, name: &str, targets: &[Entity]) -> bool {
    let c = t.hand(p, name);
    let mut b = t.cast(p, c);
    for e in targets {
        b = b.target(*e);
    }
    let ok = b.try_go().is_ok();
    if !ok {
        t.clear_answers();
    }
    ok
}

/// Adds `n` counters of `kind` to `id`.
pub fn add_counters(t: &mut TestGame, id: ObjectId, kind: &str, n: u32) {
    t.g.add_counters(Entity::Object(id), kind, n, None);
    t.g.recompute();
}

/// The landwalk abilities `id` has, by their text ("islandwalk"; CR 702.14a).
pub fn walks(t: &TestGame, id: ObjectId) -> Vec<String> {
    t.obj_now(id)
        .chars
        .keywords_of(mtg_engine::keywords::KeywordKind::Landwalk)
        .filter_map(|k| k.text.as_ref().map(|s| s.to_string()))
        .collect()
}

/// Checks that `id` has protection from each source in `from` and from none in `not_from`
/// (CR 702.16a): each a card put onto P1's battlefield to be checked against.
pub fn protection(t: &mut TestGame, id: ObjectId, from: &[&str], not_from: &[&str]) {
    for (names, want) in [(from, true), (not_from, false)] {
        for name in names {
            let src = t.battlefield(P1, name);
            t.g.recompute();
            assert_eq!(
                t.g.protected_from(id, src),
                want,
                "protection from {name}: {want}"
            );
        }
    }
}
