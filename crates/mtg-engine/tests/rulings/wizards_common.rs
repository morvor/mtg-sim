//! Helpers of the tests that play out what Wizards' rules team answered on Bluesky
//! (`docs/wizards-answers/README.md`).

use crate::r_s04_common::add_mana;
use mtg_engine::ability::AbilityKind;
use mtg_engine::events::Event;
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::*;
use mtg_engine::*;

/// A game of `n` players in P0's precombat main phase.
pub fn game_of(n: usize) -> TestGame {
    let mut t = TestGame::new(n);
    t.set_step(P0, Step::PrecombatMain);
    t
}

pub fn pl(p: PlayerId) -> Entity {
    Entity::Player(p)
}

/// Ten mana of each type in `p`'s pool.
pub fn rich(t: &mut TestGame, p: PlayerId) {
    for ty in [
        ManaType::W,
        ManaType::U,
        ManaType::B,
        ManaType::R,
        ManaType::G,
        ManaType::C,
    ] {
        add_mana(t, p, ty, 10);
    }
}

/// Empties `p`'s mana pool.
pub fn no_mana(t: &mut TestGame, p: PlayerId) {
    t.g.players[p.idx()].mana_pool = Default::default();
}

/// The mana in `p`'s pool.
pub fn mana(t: &TestGame, p: PlayerId) -> usize {
    t.g.player(p).mana_pool.total()
}

/// `p`'s speed becomes `n`.
pub fn set_speed(t: &mut TestGame, p: PlayerId, n: u32) {
    t.g.players[p.idx()].speed = Some(n);
    t.recompute();
}

pub fn speed(t: &TestGame, p: PlayerId) -> Option<u32> {
    t.g.player(p).speed
}

/// Whether the object (followed across zone changes) has an activated ability whose text
/// contains `needle` now.
pub fn has_activated(t: &mut TestGame, id: ObjectId, needle: &str) -> bool {
    t.g.recompute();
    t.obj_now(id)
        .chars
        .abilities
        .iter()
        .any(|a| matches!(a.kind, AbilityKind::Activated(_)) && a.text.contains(needle))
}

/// Whether the object (followed across zone changes) has the subtype now.
pub fn is_a(t: &mut TestGame, id: ObjectId, subtype: &str) -> bool {
    t.g.recompute();
    t.obj_now(id).chars.has_subtype(subtype)
}

/// The cards `p` has drawn this turn.
pub fn drawn(t: &TestGame, p: PlayerId) -> usize {
    t.g.turn_events
        .iter()
        .filter(|e| matches!(e, Event::Drew { player, .. } if *player == p))
        .count()
}

/// Puts a stack of basic lands on top of `p`'s library, so that drawing is safe.
pub fn islands_on_top(t: &mut TestGame, p: PlayerId, n: usize) {
    for _ in 0..n {
        t.library_top(p, "Island");
    }
}

pub fn ready(t: &mut TestGame, id: ObjectId) {
    let id = t.g.current(id);
    t.g.objects[id.0 as usize].summoning_sick = false;
}
