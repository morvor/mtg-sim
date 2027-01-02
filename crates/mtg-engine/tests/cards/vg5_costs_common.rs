//! Helpers shared by `vg5_life_statics.rs`, `vg5_mill.rs`, `vg5_tap.rs` and
//! `vg5_sacrifice.rs`: refusals, alternative costs, choices' bounds, controlled permanents.

#![allow(dead_code)]

use super::vg5_common::*;
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// Whether `id` has an activated ability whose text contains `text`.
pub fn has_act(t: &mut TestGame, id: ObjectId, text: &str) -> bool {
    ability_text(t, id, text, |k| matches!(k, AbilityKind::Activated(_)))
}

/// Whether `id` has a triggered ability whose text contains `text`.
pub fn has_trigger(t: &mut TestGame, id: ObjectId, text: &str) -> bool {
    ability_text(t, id, text, |k| matches!(k, AbilityKind::Triggered(_)))
}

fn ability_text(
    t: &mut TestGame,
    id: ObjectId,
    text: &str,
    kind: impl Fn(&AbilityKind) -> bool,
) -> bool {
    t.g.recompute();
    let text = text.to_lowercase();
    t.obj_now(id)
        .chars
        .abilities
        .iter()
        .any(|a| kind(&a.kind) && a.text.to_lowercase().contains(&text))
}

/// Asserts that P0 can't cast `card` (at `targets`) with `m`; it stays where it is and
/// leftover answers are dropped.
pub fn refused_with(t: &mut TestGame, card: ObjectId, m: CastMethod, targets: &[Entity]) {
    let zone = t.zone(card);
    let life = t.life(P0);
    for e in targets {
        t.answer_targets(P0, &[*e]);
    }
    let r = t.cast(P0, card).method(m).try_go();
    assert!(r.is_err(), "it can't be cast");
    t.clear_answers();
    assert_eq!(t.zone(card), zone, "it stays where it was");
    assert_eq!(t.life(P0), life, "nothing was paid");
}

/// [`refused_with`] for a normal casting.
pub fn refused(t: &mut TestGame, card: ObjectId, targets: &[Entity]) {
    refused_with(t, card, CastMethod::Normal, targets);
}

/// The alternative way of casting `card` that its own text gives P0, if there is one now.
pub fn alt(t: &TestGame, card: ObjectId) -> Option<CastMethod> {
    t.g.cast_options(P0, card)
        .into_iter()
        .map(|o| o.method)
        .find(|m| matches!(m, CastMethod::Alternative(_)))
}

/// Asserts that P0 can't cast `card` for its own alternative cost: it isn't offered, or
/// casting it that way fails.
pub fn alt_refused(t: &mut TestGame, card: ObjectId, targets: &[Entity]) {
    if let Some(m) = alt(t, card) {
        refused_with(t, card, m, targets);
    }
}

/// How many of `ids` are tapped.
pub fn tapped_n(t: &TestGame, ids: &[ObjectId]) -> usize {
    ids.iter().filter(|i| t.obj_now(**i).tapped).count()
}

/// The minimum and maximum of the most recent "choose entities" decision.
pub fn last_bounds(t: &TestGame) -> (u32, u32) {
    t.offered()
        .into_iter()
        .rev()
        .find_map(|(_, d)| match d {
            Decision::ChooseEntities { min, max, .. } => Some((min, max)),
            _ => None,
        })
        .expect("no choice was asked")
}

/// The minimum and maximum of P0's most recent target choice.
pub fn target_bounds(t: &TestGame) -> (u32, u32) {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(p, d)| match d {
            Decision::ChooseTargets { min, max, .. } if p == P0 => Some((min, max)),
            _ => None,
        })
        .expect("no target choice")
}

/// Asserts that the most recent "choose entities" decision offered exactly `want` (in any
/// order), each named by the object it was at the time or has become since (CR 400.7).
pub fn chose_from(t: &TestGame, want: &[ObjectId]) {
    let mut got: Vec<ObjectId> = last_offered(t)
        .iter()
        .filter_map(|e| e.object())
        .map(|o| t.g.current(o))
        .collect();
    let mut want: Vec<ObjectId> = want.iter().map(|o| t.g.current(*o)).collect();
    got.sort();
    want.sort();
    assert_eq!(got, want, "the objects offered");
}

/// How many yes/no questions `p` has been asked.
pub fn yes_no_asked(t: &TestGame, p: PlayerId) -> usize {
    t.asked()
        .iter()
        .filter(|(q, d)| *q == p && matches!(d, Decision::YesNo { .. }))
        .count()
}

/// Puts P1's Mind Control on `id`: P1 controls it (P0 still owns it).
pub fn p1_steals(t: &mut TestGame, id: ObjectId) -> ObjectId {
    let mc = t.battlefield(P1, "Mind Control");
    assert!(t.g.attach(mc, obj(id)));
    t.g.recompute();
    assert_eq!(t.obj_now(id).controller, P1);
    mc
}

/// Moves to `p`'s next upkeep and resolves what triggers there.
pub fn upkeep(t: &mut TestGame, p: PlayerId) {
    if t.g.turn.active == p && t.g.turn.step == Step::Upkeep {
        t.advance_to(p, Step::Draw);
    }
    t.advance_to(p, Step::Upkeep);
    t.resolve_all();
}

/// Moves to `p`'s next precombat main phase, resolving nothing on the way but what the
/// game itself resolves as the players pass.
pub fn main_phase(t: &mut TestGame, p: PlayerId) {
    if t.g.turn.active == p && t.g.turn.step == Step::PrecombatMain {
        t.advance_to(p, Step::End);
    }
    t.advance_to(p, Step::PrecombatMain);
}

/// The life totals of the first `want.len()` players.
pub fn lives(t: &TestGame, want: &[i32]) {
    let got: Vec<i32> = (0..want.len()).map(|i| t.life(PlayerId(i as u8))).collect();
    assert_eq!(got, want, "life totals");
}

/// The graveyard sizes of the first `want.len()` players.
pub fn yards(t: &TestGame, want: &[usize]) {
    let got: Vec<usize> = (0..want.len())
        .map(|i| t.graveyard_size(PlayerId(i as u8)))
        .collect();
    assert_eq!(got, want, "graveyard sizes");
}

/// Puts `names` on top of `p`'s library, the first one on top.
pub fn on_top(t: &mut TestGame, p: PlayerId, names: &[&str]) -> Vec<ObjectId> {
    let mut v: Vec<ObjectId> = names.iter().rev().map(|n| t.library_top(p, n)).collect();
    v.reverse();
    v
}

/// Puts `names` on top of P0's library (the first one on top) and queues P0's answer to a
/// scry of that many cards: all of them go to the bottom.
pub fn will_scry(t: &mut TestGame, names: &[&str]) -> Vec<ObjectId> {
    let ids = on_top(t, P0, names);
    t.answer(P0, DecisionKind::Scry, Answer::Split(vec![], ids.clone()));
    ids
}

/// Asserts that P0 has scried `counts` cards (one entry per scry) and that `ids` are now
/// at the bottom of their library.
pub fn scried(t: &TestGame, counts: &[usize], ids: &[ObjectId]) {
    assert_eq!(scries(t), counts, "cards scried");
    let mut bottom: Vec<ObjectId> = t.g.player(P0).library[..ids.len()].to_vec();
    let mut want: Vec<ObjectId> = ids.iter().map(|i| t.g.current(*i)).collect();
    bottom.sort();
    want.sort();
    assert_eq!(bottom, want, "put on the bottom");
}

/// Puts `names` on top of P0's library (the first one on top) and queues P0's answer to a
/// surveil of that many cards: the first goes to the graveyard, the others stay on top.
pub fn will_surveil(t: &mut TestGame, names: &[&str]) -> Vec<ObjectId> {
    let ids = on_top(t, P0, names);
    t.answer(
        P0,
        DecisionKind::Surveil,
        Answer::Split(ids[1..].to_vec(), ids[..1].to_vec()),
    );
    ids
}

/// Asserts that P0 has surveilled `counts` cards (one entry per surveil), and that the
/// first of `ids` went to the graveyard and the others are still on top.
pub fn surveilled(t: &TestGame, counts: &[usize], ids: &[ObjectId]) {
    assert_eq!(surveils(t), counts, "cards surveilled");
    assert!(is_in(t, ids[0], Zone::Graveyard(P0)));
    for (i, id) in ids[1..].iter().enumerate() {
        let l = &t.g.player(P0).library;
        assert_eq!(l[l.len() - 1 - i], *id, "still on top");
    }
}

/// Casts the second face (Adventure) of `card` from P0's hand, paid with `lands`, and
/// returns the card.
pub fn cast_adventure(
    t: &mut TestGame,
    name: &str,
    lands: &[&str],
    targets: &[Entity],
) -> ObjectId {
    for l in lands {
        t.battlefield(P0, l);
    }
    let c = t.hand(P0, name);
    for e in targets {
        t.answer_targets(P0, &[*e]);
    }
    t.cast(P0, c).method(CastMethod::Half(1)).go();
    t.resolve_all();
    c
}
