//! Helpers for the `vg5_*keywords*` structure-coverage tests: spells and static abilities
//! that grant (or restrict with) keywords.

#![allow(dead_code)]

pub use super::structure_activated_2::act;
pub use super::vg5_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::{Stage, Step};
use mtg_engine::types::Color;
use mtg_engine::*;

/// Asserts that `p`'s most recent target choice offered every one of `yes` and none of `no`.
pub fn offers_to(t: &TestGame, p: PlayerId, yes: &[Entity], no: &[Entity]) {
    let o = target_choices(t, p).pop().expect("no target choice");
    for e in yes {
        assert!(o.contains(e), "{e:?} is a legal target");
    }
    for e in no {
        assert!(!o.contains(e), "{e:?} isn't a legal target");
    }
}

/// The fewest and most targets of the most recent target choice.
pub fn target_range(t: &TestGame) -> (u32, u32) {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(_, d)| match d {
            Decision::ChooseTargets { min, max, .. } => Some((min, max)),
            _ => None,
        })
        .expect("no target choice")
}

/// How many modes the most recent choice of modes allowed: at least and at most, and
/// whether one mode could be chosen more than once.
pub fn mode_range(t: &TestGame) -> (u32, u32, bool) {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(_, d)| match d {
            Decision::ChooseModes {
                min,
                max,
                allow_repeat,
                ..
            } => Some((min, max, allow_repeat)),
            _ => None,
        })
        .expect("no choice of modes")
}

/// The candidates of the most recent (untargeted) choice among entities asked of `p`.
pub fn chosen_among(t: &TestGame, p: PlayerId) -> Vec<Entity> {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(q, d)| match d {
            Decision::ChooseEntities { candidates, .. } if q == p => Some(candidates),
            _ => None,
        })
        .expect("no choice was asked")
}

/// Whether `p` can target `e` with the spell `name`: casts it (paid with new lands) at
/// `dummy`, which must be a legal target, resolves it, and looks at the targets offered.
pub fn can_target(t: &mut TestGame, p: PlayerId, name: &str, e: Entity, dummy: Entity) -> bool {
    let c = pay(t, p, name);
    t.cast(p, c).target(dummy).go();
    t.resolve_all();
    let o = target_choices(t, p).pop().expect("no target choice");
    assert!(o.contains(&dummy), "{name} can target the dummy");
    o.contains(&e)
}

/// The colors `id` has protection from, as shown by which one-color spells its controller
/// casts can't target it (each spell is cast at a new Hill Giant instead).
pub fn protected_from(t: &mut TestGame, id: ObjectId) -> Vec<Color> {
    let p = t.obj_now(id).controller;
    let spells = [
        "Swords to Plowshares",
        "Unsummon",
        "Murder",
        "Lightning Bolt",
        "Giant Growth",
    ];
    let mut out = vec![];
    for (c, s) in Color::ALL.iter().zip(spells) {
        let dummy = t.battlefield(p, "Hill Giant");
        if !can_target(t, p, s, obj(id), obj(dummy)) {
            out.push(*c);
        }
    }
    out
}

/// Queues P0's answer to a "choose a color" choice.
pub fn choose_color(t: &mut TestGame, c: Color) {
    let i = Color::ALL.iter().position(|x| *x == c).unwrap();
    t.answer(P0, DecisionKind::Option, Answer::Index(i));
}

/// How many "choose an option" (a color, here) choices have been asked.
pub fn options_asked(t: &TestGame) -> usize {
    t.asked()
        .iter()
        .filter(|(_, d)| matches!(d, Decision::ChooseOption { .. }))
        .count()
}

/// Casts `name` from P0's hand (paid with the lands `pay` adds) choosing all of `targets`
/// for its one target slot, and resolves the stack.
pub fn cast_at_all(t: &mut TestGame, name: &str, targets: &[Entity]) {
    let c = pay(t, P0, name);
    t.cast(P0, c).targets(targets).go();
    t.resolve_all();
}

/// Casts the Adventure of `name` from P0's hand, paid with one of each of `lands`, with
/// `targets` for its target slot if there are any, resolves it, and checks the card is
/// exiled (CR 716.3d).
pub fn cast_adventure(t: &mut TestGame, name: &str, lands: &[&str], targets: &[Entity]) {
    for l in lands {
        t.battlefield(P0, l);
    }
    let c = t.hand(P0, name);
    if !targets.is_empty() {
        t.answer_targets(P0, targets);
    }
    t.cast(P0, c).method(CastMethod::Half(1)).go();
    t.resolve_all();
    assert_eq!(untapped_lands(t), 0, "the Adventure's mana cost is paid");
    assert_eq!(
        t.zone(c),
        mtg_engine::object::Zone::Exile,
        "exiled on an adventure"
    );
}

/// The number of untapped lands P0 controls.
pub fn untapped_lands(t: &TestGame) -> usize {
    t.g.battlefield
        .iter()
        .filter(|id| {
            let o = t.obj_now(**id);
            o.controller == P0 && o.chars.is_land() && !o.tapped
        })
        .count()
}

/// Moves to P0's next precombat main phase.
pub fn p0_next_main(t: &mut TestGame) {
    after_turn(t);
    t.advance_to(P0, Step::PrecombatMain);
    t.resolve_all();
}

/// P1 declares `attackers` attacking P0 on P1's (next) turn; stops in the declare
/// attackers step.
pub fn p1_declared(t: &mut TestGame, attackers: &[ObjectId]) {
    if t.g.turn.active != P1 {
        t.set_step(P1, Step::PrecombatMain);
    }
    let a: Vec<_> = attackers.iter().map(|c| (*c, pl(P0))).collect();
    declare(t, &a);
    t.advance_to(P1, Step::DeclareAttackers);
    t.resolve_all();
}

/// The defending player `dp` declares `blocks` (blocker, attacker); stops in the declare
/// blockers step with its triggers on the stack.
pub fn blocked(t: &mut TestGame, dp: PlayerId, blocks: &[(ObjectId, ObjectId)]) {
    let ap = t.g.turn.active;
    block(t, dp, blocks);
    t.advance_to(ap, Step::DeclareBlockers);
}

/// The creatures blocking `a`.
pub fn blockers_of(t: &TestGame, a: ObjectId) -> Vec<ObjectId> {
    t.g.combat.as_ref().expect("no combat").blockers_of(a)
}

/// Whether the declaration rules let `c` attack `e` now, as the engine's checks of single
/// creatures see it.
pub fn may_attack(t: &mut TestGame, c: ObjectId, e: Entity) -> bool {
    t.g.recompute();
    t.g.can_attack(c) && t.g.can_attack_target(c, e)
}

/// The active player declares `c` attacking `e` (from a main phase before combat); whether
/// it attacks. Stops in the declare attackers step, or past it when nothing attacks.
pub fn attacks(t: &mut TestGame, c: ObjectId, e: Entity) -> bool {
    declare(t, &[(c, e)]);
    let ok = t.g.run_until(10_000, |g| {
        g.turn.stage == Stage::Priority
            && matches!(
                g.turn.step,
                Step::DeclareAttackers | Step::EndOfCombat | Step::PostcombatMain
            )
    });
    assert!(ok, "combat was reached");
    t.clear_answers();
    t.g.turn.step == Step::DeclareAttackers && t.g.is_attacking(c)
}

/// Destroys `id` ("destroy", which may be replaced or prevented); whether it left the
/// battlefield.
pub fn destroyed(t: &mut TestGame, id: ObjectId) -> bool {
    kill(t, id);
    !t.on_battlefield(id)
}

/// Puts `name`, owned by `owner`, onto the battlefield under `controller`'s control.
pub fn owned_by(t: &mut TestGame, owner: PlayerId, controller: PlayerId, name: &str) -> ObjectId {
    let id = t.battlefield(owner, name);
    let o = &mut t.g.objects[id.0 as usize];
    o.controller = controller;
    o.base_controller = controller;
    t.g.recompute();
    id
}

/// Puts `n` cards `name` into `p`'s graveyard.
pub fn gy_n(t: &mut TestGame, p: PlayerId, name: &str, n: usize) {
    for _ in 0..n {
        t.graveyard(p, name);
    }
}

/// The texts of `id`'s activated abilities.
pub fn activated(t: &mut TestGame, id: ObjectId) -> Vec<String> {
    t.g.recompute();
    t.obj_now(id)
        .chars
        .abilities
        .iter()
        .filter(|a| matches!(a.kind, mtg_engine::ability::AbilityKind::Activated(_)))
        .map(|a| a.text.to_string())
        .collect()
}
