//! Shared helpers for the rulings item `rulings-oct26-3` (`r_oct26_3_*.rs`): the rulings of
//! Star Trek's cards from L to Z. (The helpers of earlier batches are used too.)

#![allow(dead_code)]

use mtg_engine::events::Event;
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

pub const YOU: Entity = Entity::Player(P0);
pub const FOE: Entity = Entity::Player(P1);

/// Whether the permanent is on the battlefield and phased in.
pub fn phased_in(t: &TestGame, id: ObjectId) -> bool {
    t.g.permanents().any(|o| o.id == id)
}

/// The +1/+1 counters put on `id` this turn, one entry for each event.
pub fn counter_events(t: &TestGame, id: ObjectId) -> Vec<u32> {
    t.g.turn_events
        .iter()
        .filter_map(|ev| match ev {
            Event::CountersAdded {
                target, kind, n, ..
            } if *target == Entity::Object(id) && kind.as_str() == counters::PLUS1 => Some(*n),
            _ => None,
        })
        .collect()
}

/// `p` gains `n` life as one event, and the triggers it causes are put on the stack.
pub fn gain(t: &mut TestGame, p: PlayerId, n: u32) {
    t.g.gain_life(p, n);
    t.g.flush_events();
    t.settle();
}

/// Puts the permanent into its owner's graveyard, and the triggers are put on the stack.
pub fn dies(t: &mut TestGame, id: ObjectId) {
    crate::r_s02_common::destroy(t, id);
    assert!(!t.on_battlefield(id));
}

/// Lands with `n` different names under `p`'s control.
pub fn differently_named_lands(t: &mut TestGame, p: PlayerId, n: usize) -> Vec<ObjectId> {
    let names = [
        "Forest",
        "Island",
        "Swamp",
        "Plains",
        "Mountain",
        "Wastes",
        "Rogue's Passage",
        "Evolving Wilds",
    ];
    names[..n].iter().map(|l| t.battlefield(p, l)).collect()
}

/// A Siege (Invasion of Azgol) `controller` controls and `protector` protects.
pub fn siege(t: &mut TestGame, controller: PlayerId, protector: PlayerId) -> ObjectId {
    let id = t.battlefield(controller, "Invasion of Azgol");
    t.g.objects[id.0 as usize].choices.player = Some(protector);
    t.g.dirty = true;
    assert_eq!(mtg_engine::battle::protector(&t.g, id), Some(protector));
    id
}

/// What each player gained and lost of life this turn, in order.
pub fn life_events(t: &TestGame) -> Vec<(PlayerId, i64)> {
    t.g.turn_events
        .iter()
        .filter_map(|ev| match ev {
            Event::LifeGained { player, amount } => Some((*player, i64::from(*amount))),
            Event::LifeLost { player, amount } => Some((*player, -i64::from(*amount))),
            _ => None,
        })
        .collect()
}

pub const SPOCK: &str = "Mr. Spock, Science Officer";

pub const NOG: &str = "Nog, Ambitious Cadet";

/// P0 activates Nog's `n`th activated ability (0: "If Nog is a Rogue, ...", 1: "If Nog is a
/// Scout, ..."); it stays on the stack.
pub fn use_nog(t: &mut TestGame, nog: ObjectId, n: usize) {
    crate::r_s04_common::add_mana(t, P0, ManaType::C, if n == 0 { 1 } else { 3 });
    t.activate(P0, nog, n, &[]).unwrap();
}

/// Nog with both of his activated abilities resolved, the first and then the second.
pub fn officer_nog() -> (TestGame, ObjectId) {
    crate::r_s01_common::supported(NOG);
    let mut t = TestGame::new(2);
    let nog = t.battlefield(P0, NOG);
    use_nog(&mut t, nog, 0);
    t.resolve_all();
    use_nog(&mut t, nog, 1);
    t.resolve_all();
    (t, nog)
}

/// The subtypes `id` has.
pub fn types(t: &TestGame, id: ObjectId) -> Vec<String> {
    let o = t.obj_now(id);
    o.chars.subtypes.iter().map(|s| s.to_string()).collect()
}

/// How many abilities "Whenever Nog becomes tapped, surveil 2." he has.
pub fn surveils(t: &TestGame, id: ObjectId) -> usize {
    let abilities = &t.obj_now(id).chars.abilities;
    abilities
        .iter()
        .filter(|a| {
            matches!(a.kind, mtg_engine::ability::AbilityKind::Triggered(_))
                && a.text.contains("becomes tapped")
        })
        .count()
}
