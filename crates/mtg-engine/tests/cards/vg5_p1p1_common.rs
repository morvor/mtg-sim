//! Helpers for the `vg5_p1p1_*` and `vg5_spell_tokens_c` structure-coverage tests: boards
//! with the usual decoys, counters, target slots, and keywords that end with the turn.

#![allow(dead_code)]

pub use super::structure_activated_2::act;
pub use super::vg5_common::*;
use mtg_engine::decision::Decision;
use mtg_engine::events::Event;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::CastMethod;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::*;

/// The usual board: P0's Grizzly Bears (2/2), Hill Giant (3/3) and Voltaic Key, P1's
/// Centaur Courser (3/3) and Voltaic Key, and a creature card in each graveyard.
pub struct Board {
    pub mine: ObjectId,
    pub other: ObjectId,
    pub rock: ObjectId,
    pub theirs: ObjectId,
    pub their_rock: ObjectId,
    pub dead: ObjectId,
    pub their_dead: ObjectId,
}

pub fn board(t: &mut TestGame) -> Board {
    Board {
        mine: t.battlefield(P0, "Grizzly Bears"),
        other: t.battlefield(P0, "Hill Giant"),
        rock: t.battlefield(P0, "Voltaic Key"),
        theirs: t.battlefield(P1, "Centaur Courser"),
        their_rock: t.battlefield(P1, "Voltaic Key"),
        dead: t.graveyard(P0, "Savannah Lions"),
        their_dead: t.graveyard(P1, "Savannah Lions"),
    }
}

impl Board {
    /// What "target creature" may not be: noncreature permanents, creature cards in
    /// graveyards, players.
    pub fn not_creatures(&self) -> Vec<Entity> {
        vec![
            obj(self.rock),
            obj(self.their_rock),
            obj(self.dead),
            obj(self.their_dead),
            pl(P0),
            pl(P1),
        ]
    }

    /// What "target creature you control" may not be.
    pub fn not_my_creatures(&self) -> Vec<Entity> {
        let mut v = self.not_creatures();
        v.push(obj(self.theirs));
        v
    }

    /// P0's most recent target choice was "target creature": every creature, nothing else.
    pub fn offered_creatures(&self, t: &TestGame) {
        offers(
            t,
            &[obj(self.mine), obj(self.other), obj(self.theirs)],
            &self.not_creatures(),
        );
    }

    /// P0's most recent target choice was "target creature you control".
    pub fn offered_mine(&self, t: &TestGame) {
        offers(
            t,
            &[obj(self.mine), obj(self.other)],
            &self.not_my_creatures(),
        );
    }
}

/// The number of +1/+1 counters on `id`.
pub fn plus(t: &TestGame, id: ObjectId) -> u32 {
    t.counters(id, "+1/+1")
}

/// The number of -1/-1 counters on `id`.
pub fn minus(t: &TestGame, id: ObjectId) -> u32 {
    t.counters(id, "-1/-1")
}

/// Puts `n` counters of a kind on `id` (put there by no player).
pub fn put(t: &mut TestGame, id: ObjectId, kind: &str, n: u32) {
    t.g.add_counters(obj(id), kind, n, None);
    t.g.recompute();
}

/// The last `n` target choices of P0 (one per target slot of the last spell or ability):
/// the candidates and the fewest and most targets of each.
pub fn slots(t: &TestGame, n: usize) -> Vec<(Vec<Entity>, u32, u32)> {
    let mut v: Vec<_> = t
        .asked()
        .into_iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseTargets {
                candidates,
                min,
                max,
                ..
            } if p == P0 => Some((candidates, min, max)),
            _ => None,
        })
        .collect();
    assert!(v.len() >= n, "{n} target choices");
    v.split_off(v.len() - n)
}

/// Asserts that a target slot offered every one of `yes` and none of `no`.
pub fn slot_offers(s: &(Vec<Entity>, u32, u32), yes: &[Entity], no: &[Entity]) {
    for e in yes {
        assert!(s.0.contains(e), "{e:?} is a legal target");
    }
    for e in no {
        assert!(!s.0.contains(e), "{e:?} isn't a legal target");
    }
}

/// Casts `name` from P0's hand (paid with the lands `pay` adds) with these targets for each
/// target slot (none for an "up to one" slot declined), and resolves the stack.
pub fn cast_slots(t: &mut TestGame, name: &str, slots: &[&[Entity]]) -> ObjectId {
    let c = pay(t, P0, name);
    for s in slots {
        t.answer_targets(P0, s);
    }
    t.cast(P0, c).go();
    t.resolve_all();
    c
}

/// Casts the other half (an Omen or Adventure) of `name` from P0's hand, paid with one of
/// each of `lands`, with these targets for each slot, and resolves the stack.
pub fn cast_half(t: &mut TestGame, name: &str, lands: &[&str], slots: &[&[Entity]]) -> ObjectId {
    let ls: Vec<_> = lands.iter().map(|l| t.battlefield(P0, l)).collect();
    let c = t.hand(P0, name);
    for s in slots {
        t.answer_targets(P0, s);
    }
    t.cast(P0, c).method(CastMethod::Half(1)).go();
    for l in ls {
        assert!(tapped(t, l), "its mana cost is paid");
    }
    t.resolve_all();
    c
}

/// Whether P1 can target `id` (casting Shock at P1 themself).
pub fn p1_can_target(t: &mut TestGame, id: ObjectId) -> bool {
    let c = pay(t, P1, "Shock");
    t.cast(P1, c).target(P1).go();
    t.resolve_all();
    target_choices(t, P1)
        .pop()
        .expect("no target choice")
        .contains(&obj(id))
}

/// Checks that `id` has the keywords `ks` and `decoy` has none of them, with what
/// indestructible and hexproof do; that they end with the turn; and that `id`'s +1/+1
/// counters stay.
pub fn until_eot(t: &mut TestGame, id: ObjectId, decoy: ObjectId, ks: &[KeywordKind]) {
    let n = plus(t, id);
    for k in ks {
        assert!(kw(t, id, *k), "gains {k:?}");
        assert!(!kw(t, decoy, *k), "only the target gains {k:?}");
    }
    let hexproof = ks.contains(&KeywordKind::Hexproof);
    let indestructible = ks.contains(&KeywordKind::Indestructible);
    if hexproof {
        assert!(!p1_can_target(t, id), "hexproof");
        assert!(p1_can_target(t, decoy));
    }
    if indestructible {
        kill(t, id);
        assert!(t.on_battlefield(id), "indestructible");
    }
    after_turn(t);
    for k in ks {
        assert!(!kw(t, id, *k), "{k:?} ends with the turn");
    }
    assert_eq!(plus(t, id), n, "the counters stay");
    if hexproof {
        assert!(p1_can_target(t, id));
    }
    if indestructible {
        kill(t, id);
        assert!(!t.on_battlefield(id), "until end of turn");
    }
}

/// Moves to `p`'s next precombat main phase, resolving what triggers on the way.
pub fn next_main(t: &mut TestGame, p: PlayerId) {
    let turn = t.g.turn.number;
    if t.g.turn.active == p {
        let q = if p == P0 { P1 } else { P0 };
        t.advance_to(q, Step::Upkeep);
    }
    t.advance_to(p, Step::PrecombatMain);
    t.resolve_all();
    assert!(t.g.turn.number > turn);
}

/// How many of `p`'s lands are untapped.
pub fn untapped_lands(t: &TestGame, p: PlayerId) -> usize {
    t.g.battlefield
        .iter()
        .filter(|id| {
            let o = t.obj_now(**id);
            o.controller == p && o.chars.is_land() && !o.tapped
        })
        .count()
}

/// A Human creature token of `p`'s, 1/1 (from Gather the Townsfolk, which makes two).
pub fn human_tokens(t: &mut TestGame, p: PlayerId) -> Vec<ObjectId> {
    let c = pay(t, p, "Gather the Townsfolk");
    t.cast(p, c).go();
    t.resolve_all();
    let v = tokens(t, p, "Human");
    assert_eq!(v.len(), 2);
    v
}

/// `source` deals `n` noncombat damage to `to`, and what triggers resolves.
pub fn hit(t: &mut TestGame, source: ObjectId, to: Entity, n: u32) {
    t.g.deal_damage(source, to, n, false);
    t.resolve_all();
}

/// Whether the card `id` was revealed this turn.
pub fn revealed(t: &TestGame, id: ObjectId) -> bool {
    t.g.turn_events.iter().any(
        |e| matches!(e, Event::Custom { name, obj: Some(o), .. } if name == mtg_engine::reveal::REVEALED && *o == id),
    )
}

/// The candidates of P0's most recent untargeted choice, in the order they were created.
pub fn p0_chose_among(t: &TestGame) -> Vec<Entity> {
    let mut v = t
        .asked()
        .into_iter()
        .rev()
        .find_map(|(p, d)| match d {
            Decision::ChooseEntities { candidates, .. } if p == P0 => Some(candidates),
            _ => None,
        })
        .expect("no choice was asked");
    v.sort_by_key(|e| e.object());
    v
}
