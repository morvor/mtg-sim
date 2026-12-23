//! Helpers for the `vg4e_damage_*` structure-coverage tests (item `verified-gap-4`):
//! triggered abilities about damage (dealing it, preventing it, or triggering on it).

#![allow(dead_code)]

pub use super::vg4a_common::*;
use mtg_engine::events::Event;
use mtg_engine::*;

/// Every player's life total, in turn order.
pub fn lives(t: &TestGame) -> Vec<i32> {
    t.g.players.iter().map(|p| p.life).collect()
}

fn declare_and_check(
    t: &mut TestGame,
    attackers: &[(ObjectId, Entity)],
    blocks: &[(ObjectId, ObjectId)],
) {
    let ap = t.g.turn.active;
    declare(t, attackers);
    let mut dps: Vec<PlayerId> = blocks.iter().map(|b| t.obj_now(b.0).controller).collect();
    dps.dedup();
    for dp in dps {
        let v: Vec<_> = blocks
            .iter()
            .copied()
            .filter(|b| t.obj_now(b.0).controller == dp)
            .collect();
        block(t, dp, &v);
    }
    if !t.g.turn.step.is_combat() {
        t.advance_to(ap, Step::BeginningOfCombat);
    }
    t.advance_to(ap, Step::DeclareAttackers);
    for (a, _) in attackers {
        assert!(
            t.g.combat
                .as_ref()
                .is_some_and(|c| c.attacker(*a).is_some()),
            "{} attacks",
            t.obj_now(*a).chars.name
        );
    }
    if !blocks.is_empty() {
        t.advance_to(ap, Step::DeclareBlockers);
        for (b, _) in blocks {
            assert!(
                t.g.combat
                    .as_ref()
                    .is_some_and(|c| !c.blocking(*b).is_empty()),
                "{} blocks",
                t.obj_now(*b).chars.name
            );
        }
    }
}

/// The active player attacks as told; combat ends, everything resolved. Every attack and
/// block asked for must happen.
pub fn combat(t: &mut TestGame, attackers: &[(ObjectId, Entity)], blocks: &[(ObjectId, ObjectId)]) {
    let ap = t.g.turn.active;
    declare_and_check(t, attackers, blocks);
    t.advance_to(ap, Step::EndOfCombat);
    t.resolve_all();
}

/// P0 attacks P1 with each of `attackers`, unblocked; combat ends, everything resolved.
pub fn swing(t: &mut TestGame, attackers: &[ObjectId]) {
    let v: Vec<_> = attackers.iter().map(|a| (*a, pl(P1))).collect();
    combat(t, &v, &[]);
}

/// Like `swing`, stopping as the (first) combat damage has been dealt, with the abilities
/// that triggered on the stack: returns how many there are.
pub fn connect(t: &mut TestGame, attackers: &[ObjectId]) -> usize {
    let v: Vec<_> = attackers.iter().map(|a| (*a, pl(P1))).collect();
    connect_with(t, &v, &[])
}

pub fn connect_with(
    t: &mut TestGame,
    attackers: &[(ObjectId, Entity)],
    blocks: &[(ObjectId, ObjectId)],
) -> usize {
    let ap = t.g.turn.active;
    declare_and_check(t, attackers, blocks);
    t.advance_to(ap, Step::CombatDamage);
    t.settle();
    t.stack_len()
}

/// Declares P0's attack and stops in `step` with what triggered there on the stack: returns
/// how many abilities there are.
pub fn attack_to(
    t: &mut TestGame,
    attackers: &[(ObjectId, Entity)],
    blocks: &[(ObjectId, ObjectId)],
    step: Step,
) -> usize {
    let ap = t.g.turn.active;
    declare_and_check(t, attackers, blocks);
    t.advance_to(ap, step);
    t.settle();
    t.stack_len()
}

/// In a new turn of P0's (from any turn), P0 attacks P1 with each of `attackers` unblocked.
pub fn swing_next_turn(t: &mut TestGame, attackers: &[ObjectId]) {
    my_next_main(t);
    swing(t, attackers);
}

/// How many abilities trigger as `n` damage (combat damage or not) is dealt by `src` to `to`.
pub fn fires(t: &mut TestGame, src: ObjectId, to: Entity, n: u32, combat: bool) -> usize {
    assert_eq!(waiting(t), 0);
    t.g.deal_damage(src, to, n, combat);
    t.settle();
    t.stack_len()
}

/// Which recipients of combat damage set a "whenever ~ deals combat damage to [...]"
/// ability off, besides an opponent.
#[derive(Clone, Copy)]
pub struct Also {
    pub you: usize,
    pub battle: usize,
}

/// "a player": any player, not a battle.
pub const PLAYER: Also = Also { you: 1, battle: 0 };
/// "a player or battle".
pub const PLAYER_OR_BATTLE: Also = Also { you: 1, battle: 1 };
/// "an opponent".
pub const OPPONENT: Also = Also { you: 0, battle: 0 };

/// Checks what sets off a "whenever [a creature] deals combat damage to a player" ability.
/// `mk` makes a game where the ability's condition is true (and its targets exist), with
/// the creature. It must trigger once for combat damage to an opponent (as `also` says for
/// other recipients) and not for: noncombat damage by the same creature to the same player,
/// combat damage to a creature or a planeswalker, or another creature's combat damage.
pub fn only_combat_damage(also: Also, mk: &dyn Fn() -> (TestGame, ObjectId)) {
    let run = |what: &str, combat: bool| {
        let (mut t, src) = mk();
        let (src, to) = match what {
            "opponent" => (src, pl(P1)),
            "you" => (src, pl(P0)),
            "creature" => (src, obj(t.battlefield(P1, "Ancient Brontodon"))),
            "planeswalker" => (src, obj(t.battlefield(P1, "Ajani Goldmane"))),
            "battle" => {
                t.answer_choose(P0, &[pl(P1)]);
                let b = etb(&mut t, P0, "Invasion of Segovia");
                t.clear_answers();
                (src, obj(b))
            }
            "another" => (t.battlefield(P0, "Hill Giant"), pl(P1)),
            _ => unreachable!(),
        };
        fires(&mut t, src, to, 1, combat)
    };
    assert_eq!(run("opponent", true), 1, "combat damage to an opponent");
    assert_eq!(run("you", true), also.you, "combat damage to you");
    assert_eq!(
        run("battle", true),
        also.battle,
        "combat damage to a battle"
    );
    assert_eq!(run("opponent", false), 0, "noncombat damage");
    assert_eq!(run("creature", true), 0, "combat damage to a creature");
    assert_eq!(run("planeswalker", true), 0, "to a planeswalker");
    assert_eq!(run("another", true), 0, "another creature's damage");
}

/// `only_combat_damage` for "whenever ~ deals combat damage to a player", with nothing but
/// the card on the battlefield.
pub fn plain_trigger(n: &str) {
    only_combat_damage(PLAYER, &|| {
        let mut t = TestGame::new(2);
        let c = t.battlefield(P0, n);
        (t, c)
    });
}

/// The last yes/no question asked of `p`.
pub fn last_question(t: &TestGame, p: PlayerId) -> String {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(q, d)| match d {
            Decision::YesNo { prompt, .. } if q == p => Some(prompt),
            _ => None,
        })
        .expect("no yes/no question")
}

/// The names of the cards `p` was offered in its last choice among entities, sorted.
pub fn offered_names(t: &TestGame, p: PlayerId) -> Vec<String> {
    let c = entity_choices(t, p).pop().expect("a choice");
    names(t, &c)
}

pub fn names(t: &TestGame, es: &[Entity]) -> Vec<String> {
    let mut v: Vec<String> = es
        .iter()
        .map(|e| match e {
            Entity::Object(o) => t.obj_now(*o).chars.name.to_string(),
            e => format!("{e:?}"),
        })
        .collect();
    v.sort();
    v
}

/// The names of the cards in `p`'s hand, sorted.
pub fn hand_names(t: &TestGame, p: PlayerId) -> Vec<String> {
    let v: Vec<Entity> = hand_ids(t, p).into_iter().map(obj).collect();
    names(t, &v)
}

/// Whether the card `id` was revealed this turn.
pub fn was_revealed(t: &TestGame, id: ObjectId) -> bool {
    let name = t.obj_now(id).chars.name.clone();
    t.g.turn_events.iter().any(|e| {
        matches!(e, Event::Custom { name: n, obj: Some(o), .. }
            if n == mtg_engine::reveal::REVEALED && t.g.obj(*o).chars.name == name)
    })
}

/// The damage dealt this turn by `src` to `to`, noncombat only.
pub fn noncombat_by(t: &TestGame, src: ObjectId, to: Entity) -> u32 {
    t.g.turn_events
        .iter()
        .map(|e| match e {
            Event::Damage {
                source,
                target,
                amount,
                combat: false,
            } if *source == src && *target == to => *amount,
            _ => 0,
        })
        .sum()
}

/// Puts the cards on top of `p`'s library, the first one on top.
pub fn stack_library(t: &mut TestGame, p: PlayerId, cards: &[&str]) -> Vec<ObjectId> {
    let mut v: Vec<ObjectId> = cards.iter().rev().map(|c| t.library_top(p, c)).collect();
    v.reverse();
    v
}

/// `p` casts `name` at `targets` with its mana paid; it stays on the stack with what
/// triggered above it. Returns how many abilities triggered.
pub fn casts(t: &mut TestGame, p: PlayerId, name: &str, targets: &[Entity]) -> usize {
    let c = pay(t, p, name);
    for e in targets {
        t.answer_targets(p, &[*e]);
    }
    t.settle();
    let before = t.stack_len();
    t.cast(p, c).go();
    t.settle();
    t.stack_len() - before - 1
}

/// Asserts that the last target choice offered P0 "any target": both players, a creature of
/// each player's and a planeswalker, but no land or noncreature artifact. Call it with a
/// board made by `any_targets`.
pub struct Board {
    pub mine: ObjectId,
    pub theirs: ObjectId,
    pub walker: ObjectId,
    pub ring: ObjectId,
    pub forest: ObjectId,
}

/// A creature of each player's (big enough to survive), a planeswalker, an artifact and a
/// land of P1's.
pub fn board(t: &mut TestGame) -> Board {
    Board {
        mine: t.battlefield(P0, "Ancient Brontodon"),
        theirs: t.battlefield(P1, "Ancient Brontodon"),
        walker: t.battlefield(P1, "Ajani Goldmane"),
        ring: t.battlefield(P1, "Sol Ring"),
        forest: t.battlefield(P1, "Forest"),
    }
}

impl Board {
    pub fn any_target(&self, t: &TestGame) {
        self.any_target_for(t, P0);
    }

    pub fn any_target_for(&self, t: &TestGame, p: PlayerId) {
        let c = target_choices(t, p).pop().expect("a target choice");
        for y in [
            pl(P0),
            pl(P1),
            obj(self.mine),
            obj(self.theirs),
            obj(self.walker),
        ] {
            assert!(c.contains(&y), "{y:?} is offered");
        }
        assert!(!c.contains(&obj(self.ring)), "not an artifact");
        assert!(!c.contains(&obj(self.forest)), "not a land");
        assert_eq!(target_bounds(t), (1, 1));
    }
}

/// How many target choices `p` was asked.
pub fn aims(t: &TestGame, p: PlayerId) -> usize {
    target_choices(t, p).len()
}

/// Becomes `p`'s first main phase now (a jump, the same turn number).
pub fn jump(t: &mut TestGame, p: PlayerId) {
    t.set_step(p, Step::PrecombatMain);
}

/// Removes everything from the stack (counters it).
pub fn counter_all(t: &mut TestGame) {
    while let Some(top) = t.g.stack.last().copied() {
        t.g.counter(top, None);
    }
}

pub fn attach(t: &mut TestGame, e: ObjectId, to: ObjectId) {
    assert!(t.g.attach(e, obj(to)));
    t.g.recompute();
}

/// Crews `v` by tapping `crew` (its crew ability is the one that starts with "crew").
pub fn crew(t: &mut TestGame, v: ObjectId, by: &[ObjectId]) {
    let es: Vec<Entity> = by.iter().map(|c| obj(*c)).collect();
    t.answer_choose(P0, &es);
    act(t, P0, v, "crew", &[]).expect("crew");
    t.resolve_all();
    assert!(by.iter().all(|c| tapped(t, *c)), "the crew is tapped");
    assert!(t.obj_now(v).chars.is_creature());
}
