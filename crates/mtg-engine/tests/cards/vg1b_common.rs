//! Helpers for the `vg1b_*` structure-coverage tests (item `verified-gap-1`, half B: spell,
//! triggered and static structures that alone kept round-trip cards from being verified).
//! The tests are table-driven: each row names a real card, its minimal setup and its own
//! expected outcome, and a failing row names its card.

#![allow(dead_code)]

pub use super::structure_activated_2::{next_turn, shuffled, target_choices, untapped, with_p1p1};
pub use super::structure_seed_common::*;
pub use super::structure_triggered_5::{etb, obj};
pub use super::structure_triggered_7::{kill, tokens};
pub use super::structure_triggered_9::waiting;
use mtg_engine::decision::Decision;
use mtg_engine::testing::*;
use mtg_engine::*;

/// The candidates offered by the most recent "choose entities" decision (the cards a
/// search or a look at the top of a library lets the player take).
pub fn last_offered(t: &TestGame) -> Vec<Entity> {
    t.offered()
        .into_iter()
        .rev()
        .find_map(|(_, d)| match d {
            Decision::ChooseEntities { candidates, .. } => Some(candidates),
            _ => None,
        })
        .expect("no choice was asked")
}

/// The options of the most recent "choose an option" decision.
pub fn last_options(t: &TestGame) -> Vec<String> {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(_, d)| match d {
            Decision::ChooseOption { options, .. } => Some(options),
            _ => None,
        })
        .expect("no option was asked")
}

/// Runs `f` for each row, naming the row's card in the panic message of a failing row.
pub fn rows<R>(rows: &[R], name: impl Fn(&R) -> &str, f: impl Fn(&R)) {
    let mut failed = vec![];
    for r in rows {
        let n = name(r).to_string();
        let res = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| f(r)));
        if let Err(e) = res {
            let msg = e
                .downcast_ref::<String>()
                .cloned()
                .or_else(|| e.downcast_ref::<&str>().map(|s| s.to_string()))
                .unwrap_or_default();
            failed.push(format!("{n}: {msg}"));
        }
    }
    assert!(failed.is_empty(), "failing rows:\n{}", failed.join("\n"));
}

/// Puts `name` in `p`'s hand with `n` `land`s to pay for it.
pub fn ready(t: &mut TestGame, p: PlayerId, name: &str, land: &str, n: usize) -> ObjectId {
    t.lands(p, land, n);
    t.hand(p, name)
}

/// The damage marked on a permanent.
pub fn damage(t: &TestGame, id: ObjectId) -> i32 {
    t.obj_now(id).damage as i32
}

/// The basic lands that pay `name`'s (front face's) mana cost: one of the matching basic
/// land for each colored or hybrid symbol (the first color), one Wastes for each generic
/// or colorless mana. {X} is paid for nothing.
pub fn lands_for(name: &str) -> Vec<&'static str> {
    use mtg_engine::mana::ManaSymbol as S;
    let def = card(name);
    let mut out = vec![];
    if let Some(cost) = &def.front().chars.mana_cost {
        for s in &cost.symbols {
            match s {
                S::Generic(n) => out.extend((0..*n).map(|_| "Wastes")),
                S::Colored(c)
                | S::Hybrid(c, _)
                | S::TwoHybrid(c)
                | S::ColorlessHybrid(c)
                | S::Phyrexian(c)
                | S::PhyrexianHybrid(c, _) => out.push(c.basic_land_type()),
                S::Colorless => out.push("Wastes"),
                _ => {}
            }
        }
    }
    out
}

/// Puts `name` in `p`'s hand with the basic lands that pay its mana cost.
pub fn pay(t: &mut TestGame, p: PlayerId, name: &str) -> ObjectId {
    for l in lands_for(name) {
        t.battlefield(p, l);
    }
    t.hand(p, name)
}

/// Casts `name` from `p`'s hand (paid with the lands `pay` adds) with one target per
/// slot, and resolves the stack.
pub fn cast_resolve(t: &mut TestGame, p: PlayerId, name: &str, targets: &[Entity]) -> ObjectId {
    let c = pay(t, p, name);
    for e in targets {
        t.answer_targets(p, &[*e]);
    }
    let s = t.cast(p, c).go();
    t.resolve_all();
    s
}
