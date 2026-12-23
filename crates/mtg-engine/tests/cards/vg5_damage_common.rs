//! Helpers for the `vg5_damage_statics*`, `vg5_damage_spells*` and `vg5_p1p1_spells_b*`
//! structure-coverage tests: damage dealt and measured, combats stopped at a step, and
//! checks of what granted abilities and keywords do.

#![allow(dead_code)]

pub use super::structure_activated_2::act;
pub use super::vg5_common::*;
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::Decision;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::CardType;
use mtg_engine::*;

/// `src` deals `n` damage to `to` (combat damage if `combat`); returns how much was dealt:
/// the life lost, the damage marked or the loyalty removed. State-based actions are checked
/// after measuring, and triggers wait.
pub fn deal(t: &mut TestGame, src: ObjectId, to: Entity, n: u32, combat: bool) -> i32 {
    let taken = |t: &TestGame| match to {
        Entity::Player(p) => -t.life(p),
        Entity::Object(id) if t.obj_now(id).is(CardType::Planeswalker) => {
            -(t.counters(id, "loyalty") as i32)
        }
        Entity::Object(id) => damage(t, id),
    };
    let before = taken(t);
    t.g.deal_damage(src, to, n, combat);
    t.g.flush_events();
    let dealt = taken(t) - before;
    t.settle();
    dealt
}

/// The texts of `id`'s activated abilities.
pub fn activated(t: &mut TestGame, id: ObjectId) -> Vec<String> {
    t.g.recompute();
    t.obj_now(id)
        .chars
        .abilities
        .iter()
        .filter(|a| matches!(a.kind, AbilityKind::Activated(_)))
        .map(|a| a.text.to_string())
        .collect()
}

/// Whether `id` has the activated ability whose text contains `text`.
pub fn has_act(t: &mut TestGame, id: ObjectId, text: &str) -> bool {
    activated(t, id)
        .iter()
        .any(|a| a.to_lowercase().contains(&text.to_lowercase()))
}

/// Whether activating the ability of `src` containing `text` at `targets` is refused.
pub fn refused(t: &mut TestGame, p: PlayerId, src: ObjectId, text: &str, ts: &[Entity]) -> bool {
    let r = act(t, p, src, text, ts).is_err();
    t.clear_answers();
    r
}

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

/// The number of untapped lands `p` controls.
pub fn open_mana(t: &TestGame, p: PlayerId) -> usize {
    t.g.battlefield
        .iter()
        .filter(|id| {
            let o = t.obj_now(**id);
            o.controller == p && o.chars.is_land() && !o.tapped
        })
        .count()
}

/// The active player attacks with `attacks`, and `dp` blocks with `blocks` (blocker,
/// attacker); stops in the declare blockers step, after checking the blocks happened.
pub fn blocked(
    t: &mut TestGame,
    attacks: &[(ObjectId, Entity)],
    dp: PlayerId,
    blocks: &[(ObjectId, ObjectId)],
) {
    declare(t, attacks);
    block(t, dp, blocks);
    go_to(t, Step::DeclareBlockers);
    for (b, a) in blocks {
        let bs = t.g.combat.as_ref().expect("no combat").blockers_of(*a);
        assert!(bs.contains(b), "the block happened");
    }
}

/// P0's new Hill Giant attacks P1 and P1's new Wall of Ice (0/7) blocks it; stops in the
/// declare blockers step. Returns the attacker and the blocker.
pub fn skirmish(t: &mut TestGame) -> (ObjectId, ObjectId) {
    let giant = t.battlefield(P0, "Hill Giant");
    let wall = t.battlefield(P1, "Wall of Ice");
    blocked(t, &[(giant, pl(P1))], P1, &[(wall, giant)]);
    (giant, wall)
}

/// Moves to P0's next precombat main phase.
pub fn p0_next_main(t: &mut TestGame) {
    after_turn(t);
    t.advance_to(P0, Step::PrecombatMain);
    t.resolve_all();
}

/// Whether `p` can target `id` with a spell: `p` casts a Giant Growth at a new creature of
/// theirs, and the targets offered are looked at. (Hexproof, shroud and protection.)
pub fn can_target(t: &mut TestGame, p: PlayerId, id: ObjectId) -> bool {
    let dummy = t.battlefield(p, "Hill Giant");
    let c = pay(t, p, "Giant Growth");
    t.cast(p, c).target(dummy).go();
    t.resolve_all();
    let o = target_choices(t, p).pop().expect("no target choice");
    assert!(o.contains(&obj(dummy)));
    o.contains(&obj(id))
}

/// Destroys `id` ("destroy", which may be replaced or do nothing); whether it left the
/// battlefield.
pub fn destroyed(t: &mut TestGame, id: ObjectId) -> bool {
    kill(t, id);
    !t.on_battlefield(id)
}

/// The +1/+1 counters on `id`.
pub fn plus(t: &TestGame, id: ObjectId) -> u32 {
    t.counters(id, "+1/+1")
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

/// Puts the dungeon Lost Mine of Phandelver outside the game for P0, the only dungeon P0
/// can venture into.
pub fn lost_mine(t: &mut TestGame) {
    t.custom(
        P0,
        (*card("Lost Mine of Phandelver")).clone(),
        mtg_engine::object::Zone::Outside(P0),
    );
}

/// P0's venture marker: the dungeon's name and the room, counted from 0.
pub fn marker(t: &TestGame) -> Option<(String, usize)> {
    mtg_engine::dungeons::marker(&t.g, P0).map(|(d, r)| (t.obj_now(d).chars.name.to_string(), r))
}

/// Casting a card from a graveyard for its flashback cost.
pub fn flashback() -> mtg_engine::object::CastMethod {
    mtg_engine::object::CastMethod::Keyword(mtg_engine::keywords::KeywordKind::Flashback)
}
