//! Helpers for the `vg2b_*` table-driven structure tests (work item verified-gap-2, chunk
//! B: activated structures that draw, discard, mill, scry, surveil, look at or reveal
//! cards with riders, gain or lose life, or search a library, and that alone kept a
//! round-trip card from being verified). Each row names a real card, sets up a game, uses
//! that card's ability and asserts the result its Oracle text and the CR give: which
//! cards moved, from and to where, for whom (with an opponent decoy), every player's life
//! total, and a decoy wherever a target restriction, a cost's filter, a search or
//! look-at filter, or an activation restriction could be wrong. The rows run with
//! `vg1a_common::run_rows`, which names each failing row's card.

#![allow(dead_code)]

pub use super::structure_activated_2::{shuffled, untapped, with_p1p1};
pub use super::vg1b_common::{last_offered, last_options};
pub use super::vg2a_common::*;
use mtg_engine::decision::Decision;
pub use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// `Entity::Object(id)`.
pub fn ob(id: ObjectId) -> Entity {
    Entity::Object(id)
}

/// `Entity::Player(p)`.
pub fn pl(p: PlayerId) -> Entity {
    Entity::Player(p)
}

/// Puts real cards on top of `p`'s library so that `names[0]` is the top card, and
/// returns them top first.
pub fn stack(t: &mut TestGame, p: PlayerId, names: &[&str]) -> Vec<ObjectId> {
    let mut ids: Vec<ObjectId> = names.iter().rev().map(|n| t.library_top(p, n)).collect();
    ids.reverse();
    ids
}

/// The top `n` cards of `p`'s library, top first.
pub fn top_n(t: &TestGame, p: PlayerId, n: usize) -> Vec<ObjectId> {
    t.g.player(p)
        .library
        .iter()
        .rev()
        .take(n)
        .copied()
        .collect()
}

/// The bottom `n` cards of `p`'s library, bottom first.
pub fn bottom_n(t: &TestGame, p: PlayerId, n: usize) -> Vec<ObjectId> {
    t.g.player(p).library.iter().take(n).copied().collect()
}

/// The cards in `p`'s hand.
pub fn hand_of(t: &TestGame, p: PlayerId) -> Vec<ObjectId> {
    t.g.player(p).hand.clone()
}

/// The cards in `p`'s graveyard.
pub fn yard_of(t: &TestGame, p: PlayerId) -> Vec<ObjectId> {
    t.g.player(p).graveyard.clone()
}

/// Whether `id` (followed through its zone changes) is now in `z`.
pub fn now_in(t: &TestGame, id: ObjectId, z: Zone) -> bool {
    t.zone(id) == z
}

/// Asserts each of `ids` is now in `z`.
pub fn all_in(t: &TestGame, ids: &[ObjectId], z: Zone) {
    for id in ids {
        assert_eq!(t.zone(*id), z, "{} in {z:?}", t.obj_now(*id).chars.name);
    }
}

/// Asserts every player's life total, in player order.
pub fn lives(t: &TestGame, want: &[i32]) {
    let got: Vec<i32> = (0..want.len()).map(|i| t.life(PlayerId(i as u8))).collect();
    assert_eq!(got, want, "life totals");
}

/// Asserts every player's hand size, in player order.
pub fn hands(t: &TestGame, want: &[usize]) {
    let got: Vec<usize> = (0..want.len())
        .map(|i| t.hand_size(PlayerId(i as u8)))
        .collect();
    assert_eq!(got, want, "hand sizes");
}

/// Asserts every player's graveyard size, in player order.
pub fn yards(t: &TestGame, want: &[usize]) {
    let got: Vec<usize> = (0..want.len())
        .map(|i| t.graveyard_size(PlayerId(i as u8)))
        .collect();
    assert_eq!(got, want, "graveyard sizes");
}

/// Asserts every player's library size, in player order.
pub fn libs(t: &TestGame, want: &[usize]) {
    let got: Vec<usize> = (0..want.len())
        .map(|i| t.library_size(PlayerId(i as u8)))
        .collect();
    assert_eq!(got, want, "library sizes");
}

/// The players offered by the last target choice asked of `p`.
pub fn offered_players(t: &TestGame, p: PlayerId) -> Vec<PlayerId> {
    offered(t, p)
        .into_iter()
        .filter_map(|e| match e {
            Entity::Player(q) => Some(q),
            _ => None,
        })
        .collect()
}

/// The last target choice asked of `p` offered every player of `yes` and none of `no`.
pub fn offers_pl(t: &TestGame, p: PlayerId, yes: &[PlayerId], no: &[PlayerId]) {
    let c = offered_players(t, p);
    for y in yes {
        assert!(c.contains(y), "{y:?} offered");
    }
    for n in no {
        assert!(!c.contains(n), "{n:?} not offered");
    }
}

/// Whether the candidate `c` is the card `id` (both followed through their zone changes,
/// CR 400.7: a card offered in hand after being drawn is the library card it was).
pub fn same_card(t: &TestGame, c: &Entity, id: ObjectId) -> bool {
    matches!(c, Entity::Object(o) if t.g.current(*o) == t.g.current(id))
}

/// The last "choose entities" decision offered every one of `yes` and none of `no`.
pub fn last_offers(t: &TestGame, yes: &[ObjectId], no: &[ObjectId]) {
    let c = last_offered(t);
    for y in yes {
        assert!(
            c.iter().any(|e| same_card(t, e, *y)),
            "{} offered",
            t.obj_now(*y).chars.name
        );
    }
    for n in no {
        assert!(
            !c.iter().any(|e| same_card(t, e, *n)),
            "{} not offered",
            t.obj_now(*n).chars.name
        );
    }
}

/// Every "choose entities" decision asked of `p` so far, as its candidates.
pub fn entity_choices(t: &TestGame, p: PlayerId) -> Vec<Vec<Entity>> {
    t.offered()
        .into_iter()
        .filter_map(|(q, d)| match d {
            Decision::ChooseEntities { candidates, .. } if q == p => Some(candidates),
            _ => None,
        })
        .collect()
}

/// Whether `p` was asked any "choose entities" decision offering `id`.
pub fn was_offered(t: &TestGame, p: PlayerId, id: ObjectId) -> bool {
    entity_choices(t, p)
        .iter()
        .any(|c| c.iter().any(|e| same_card(t, e, id)))
}

/// Queues `p`'s choice of `ids` for a "choose entities" decision.
pub fn choose(t: &mut TestGame, p: PlayerId, ids: &[ObjectId]) {
    let es: Vec<Entity> = ids.iter().map(|i| ob(*i)).collect();
    t.answer_choose(p, &es);
}

/// Like `choose`, naming cards as they are now that will have moved by the choice.
pub fn choose_moved(t: &mut TestGame, p: PlayerId, ids: &[ObjectId]) {
    let es: Vec<Entity> = ids.iter().map(|i| ob(*i)).collect();
    t.answer_choose_moved(p, &es);
}

/// Puts each of `names` into `p`'s hand; returns them.
pub fn in_hand(t: &mut TestGame, p: PlayerId, names: &[&str]) -> Vec<ObjectId> {
    names.iter().map(|n| t.hand(p, n)).collect()
}

/// Moves the game to `p`'s upkeep (of the next turn of `p`), with `p` to act.
pub fn upkeep_of(t: &mut TestGame, p: PlayerId) {
    t.advance_to(p, Step::Upkeep);
}

/// Sets P0 to its own turn's precombat main phase.
pub fn p0_main(t: &mut TestGame) {
    t.set_step(P0, Step::PrecombatMain);
}

/// Puts P1's turn on (precombat main), with P1 active and P0 able to act at instant
/// speed.
pub fn p1_turn(t: &mut TestGame) {
    t.set_step(P1, Step::PrecombatMain);
}

/// Whether the ability was refused, attempted with `targets` and a scripted choice of
/// `cost` for a cost's "choose entities" decision.
pub fn refused_paying(
    t: &mut TestGame,
    p: PlayerId,
    src: ObjectId,
    text: &str,
    targets: &[Entity],
    cost: &[ObjectId],
) -> bool {
    choose(t, p, cost);
    refused(t, p, src, text, targets)
}

/// The (min, max) of the most recent "choose entities" decision that offered `id`
/// (followed through its zone changes): "you may put a card ..." lets nothing be chosen,
/// "up to two" caps the choice at two.
pub fn choice_bounds(t: &TestGame, id: ObjectId) -> (u32, u32) {
    t.offered()
        .into_iter()
        .rev()
        .find_map(|(_, d)| match d {
            Decision::ChooseEntities {
                candidates,
                min,
                max,
                ..
            } if candidates.iter().any(|c| same_card(t, c, id)) => Some((min, max)),
            _ => None,
        })
        .expect("a choice offering it")
}

/// Whether the game log has `name` revealed ("P0 reveals Shock").
pub fn revealed(t: &TestGame, name: &str) -> bool {
    t.dump_log()
        .lines()
        .any(|l| l.contains("reveals") && l.contains(name))
}

/// Whether `p` was asked to order cards (the rest "on the bottom of your library in any
/// order"; nobody orders them for "in a random order").
pub fn order_asked(t: &TestGame, p: PlayerId) -> bool {
    t.offered()
        .iter()
        .any(|(q, d)| *q == p && matches!(d, Decision::Order { .. }))
}

/// Prints every decision asked so far (for debugging a row).
pub fn dump_asked(t: &TestGame) {
    for (p, d) in t.offered() {
        if !matches!(d, Decision::Priority { .. }) {
            eprintln!("{p:?}: {d:?}");
        }
    }
}

/// Creates a predefined token ("Treasure", "Food", "Clue", ...) for `p`; returns it.
pub fn predef(t: &mut TestGame, p: PlayerId, name: &str) -> ObjectId {
    use mtg_engine::ability::{Effect, PlayerRef, Value};
    let spec = mtg_engine::tokens_predefined::predefined(name).expect("predefined token");
    let before = t.g.battlefield.clone();
    let mut ctx = mtg_engine::eval::Ctx::new(None, p);
    t.g.exec(
        &Effect::CreateToken {
            spec,
            count: Value::c(1),
            controller: PlayerRef::You,
            tapped: false,
            attacking: false,
        },
        &mut ctx,
    );
    t.g.recompute();
    let tok =
        t.g.battlefield
            .iter()
            .copied()
            .find(|id| !before.contains(id))
            .expect("no token");
    t.g.flush_events();
    t.settle();
    tok
}

/// Puts the double-faced card `name` onto `p`'s battlefield with its back face up.
pub fn back_face(t: &mut TestGame, p: PlayerId, name: &str) -> ObjectId {
    let id = t.battlefield(p, name);
    let o = &mut t.g.objects[id.0 as usize];
    o.face = mtg_engine::object::FaceState::Back;
    o.base = o
        .card
        .clone()
        .expect("a card")
        .characteristics(mtg_engine::object::FaceState::Back);
    t.g.recompute();
    id
}

/// The last "choose entities" decision asked of `p` offered every one of `yes` and none
/// of `no`.
pub fn p_offers(t: &TestGame, p: PlayerId, yes: &[ObjectId], no: &[ObjectId]) {
    let c = entity_choices(t, p)
        .pop()
        .expect("a choice asked of the player");
    for y in yes {
        assert!(
            c.iter().any(|e| same_card(t, e, *y)),
            "{} offered to {p:?}",
            t.obj_now(*y).chars.name
        );
    }
    for n in no {
        assert!(
            !c.iter().any(|e| same_card(t, e, *n)),
            "{} not offered to {p:?}",
            t.obj_now(*n).chars.name
        );
    }
}
