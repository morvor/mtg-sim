//! Shared helpers for the rulings item `rulings-oct26-2` (`r_oct26_2_*.rs`): the rulings of
//! Star Trek's cards with names from A to K. (The helpers of earlier batches are used too.)

#![allow(dead_code)]

use mtg_engine::decision::Decision;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::types::*;
use mtg_engine::*;

/// Casting a spell for an alternative cost another object's ability offers.
pub const OFFERED: CastMethod = CastMethod::Alternative(kw::offered_costs::OFFERED_ALT_COST);

/// Fourteen land names, none of them basic.
const LAND_NAMES: [&str; 14] = [
    "Andoria",
    "Bajor",
    "Cardassia Prime",
    "Ferenginar",
    "Orion",
    "Qo'noS",
    "Risa",
    "Romulus",
    "Vulcan",
    "Federation Outpost",
    "Q Continuum",
    "Quark's Bar",
    "The Unicomplex",
    "Blood Crypt",
];

/// `p` controls `n` more lands with different names, all tapped (no mana comes from them).
pub fn named_lands(t: &mut TestGame, p: PlayerId, n: usize) -> Vec<ObjectId> {
    let lands: Vec<ObjectId> = LAND_NAMES[..n]
        .iter()
        .map(|name| t.battlefield(p, name))
        .collect();
    for l in &lands {
        t.g.tap(*l);
    }
    t.g.recompute();
    lands
}

/// The Officer tokens `p` controls: each is a 1/1 red creature.
pub fn officers(t: &TestGame, p: PlayerId) -> usize {
    let tokens: Vec<_> =
        t.g.permanents()
            .filter(|o| o.controller == p && o.is_token() && o.chars.has_subtype("Officer"))
            .map(|o| o.id)
            .collect();
    for id in &tokens {
        assert_eq!(t.pt(*id), (1, 1));
        assert_eq!(t.obj(*id).chars.colors, ColorSet::single(Color::Red));
    }
    tokens.len()
}

/// The modes offered in the choices of modes asked of `p`, or made for them, since decision
/// `from`.
pub fn modes_offered(t: &TestGame, p: PlayerId, from: usize) -> Vec<Vec<usize>> {
    t.offered_since(from)
        .iter()
        .filter_map(|(q, d)| match d {
            Decision::ChooseModes { available, .. } if *q == p => Some(available.clone()),
            _ => None,
        })
        .collect()
}

/// Whether `p` was asked to choose targets since decision `from`.
pub fn asked_for_targets(t: &TestGame, p: PlayerId, from: usize) -> bool {
    !crate::r_s02_common::target_candidates(t, p, from).is_empty()
}

/// Whether `p` could respond now: with priority and a Lightning Bolt in hand, casting it is
/// one of their legal actions while something is on the stack.
pub fn can_respond(t: &mut TestGame, p: PlayerId) -> bool {
    assert!(t.stack_len() > 0);
    crate::r_s25_common::lands_for_cost(t, p, "Lightning Bolt");
    let bolt = t.hand(p, "Lightning Bolt");
    crate::r_s02_common::can_cast(t, p, bolt, CastMethod::Normal)
}
