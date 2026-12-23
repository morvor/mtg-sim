//! Helpers for the `vg4g_counters_*` structure-coverage tests (item `verified-gap-4`):
//! triggered abilities that put +1/+1 counters, second half. Most cases count the abilities
//! that trigger for an event exactly (a near miss: none), then what the ability does.

#![allow(dead_code)]

pub use super::vg4b_common::{
    crew, draws, enter_together, exactly, last_targets, mode, roll, saddle, unlock, wrath,
};
pub use super::vg4d_common::*;
pub use super::vg4f_common::{choice_bounds, only_p0_looks, plain, target_bounds};
pub use mtg_engine::ability::AbilityKind;
pub use mtg_engine::library::{scry, surveil};

/// The +1/+1 counters on `id`.
pub fn n1(t: &TestGame, id: ObjectId) -> u32 {
    t.counters(id, "+1/+1")
}

/// The +1/+1 counters on each of `ids`.
pub fn ns<const N: usize>(t: &TestGame, ids: [ObjectId; N]) -> [u32; N] {
    ids.map(|i| n1(t, i))
}

/// Queues P0's next target choice (one object).
pub fn aim(t: &mut TestGame, id: ObjectId) {
    t.answer_targets(P0, &[obj(id)]);
}

/// Puts what triggered on the stack and checks that exactly `n` objects are there.
pub fn stacked(t: &mut TestGame, n: usize, why: &str) {
    t.settle();
    assert_eq!(t.stack_len(), n, "abilities triggered: {why}");
}

/// A new `name` enters under `p`'s control, not cast and from no zone the cards care about;
/// exactly `n` abilities trigger and resolve.
pub fn enters(t: &mut TestGame, p: PlayerId, name: &str, n: usize) -> ObjectId {
    let id = t.enter(p, name);
    stacked(t, n, &format!("{name} entered for {p:?}"));
    t.resolve_all();
    t.g.current(id)
}

/// `id` moves to `z` (an effect); exactly `n` abilities trigger and resolve.
pub fn goes(t: &mut TestGame, id: ObjectId, z: Zone, n: usize) -> ObjectId {
    let cur = t.g.current(id);
    let name = t.obj_now(id).chars.name.clone();
    t.g.move_object(cur, z, MoveCause::Effect, None);
    stacked(t, n, &format!("{name} moved to {z:?}"));
    t.resolve_all();
    t.g.current(id)
}

/// `id` is destroyed; exactly `n` abilities trigger and resolve.
pub fn dying(t: &mut TestGame, id: ObjectId, n: usize) {
    let cur = t.g.current(id);
    let name = t.obj_now(id).chars.name.clone();
    t.g.destroy(cur, None);
    assert!(!t.on_battlefield(id), "{name} was destroyed");
    stacked(t, n, &format!("{name} was destroyed"));
    t.resolve_all();
}

/// `p` casts `card` with `method` (the mana must be there) at `targets`; exactly `n`
/// abilities trigger, above the spell on the stack. Answers for the triggers may already be
/// queued.
pub fn cast_card_as(
    t: &mut TestGame,
    p: PlayerId,
    card: ObjectId,
    method: CastMethod,
    targets: &[Entity],
    n: usize,
) -> ObjectId {
    let before = t.stack_len();
    for e in targets.iter().rev() {
        t.script.lock().unwrap().queues[p.idx()]
            .push_front((DecisionKind::Targets, Answer::Entities(vec![*e])));
    }
    let name = t.obj_now(card).chars.name.clone();
    let s = t.cast(p, card).method(method).go();
    stacked(t, before + 1 + n, &format!("{p:?} cast {name}"));
    s
}

/// `p` casts a new `name` from their hand, paying its mana cost, at `targets`; exactly `n`
/// abilities trigger. The spell and the abilities stay on the stack.
pub fn cast_n(t: &mut TestGame, p: PlayerId, name: &str, targets: &[Entity], n: usize) -> ObjectId {
    let c = pay(t, p, name);
    cast_card_as(t, p, c, CastMethod::Normal, targets, n)
}

/// As `cast_n`; then everything resolves. Returns what the card is now.
pub fn casts(t: &mut TestGame, p: PlayerId, name: &str, targets: &[Entity], n: usize) -> ObjectId {
    let s = cast_n(t, p, name, targets, n);
    t.resolve_all();
    t.g.current(s)
}

/// P1 casts `name` in its own turn (a jump), and exactly `n` abilities trigger; everything
/// resolves and it's P0's main phase again.
pub fn p1_casts(t: &mut TestGame, name: &str, targets: &[Entity], n: usize) -> ObjectId {
    jump(t, P1);
    let s = casts(t, P1, name, targets, n);
    jump(t, P0);
    s
}

/// P0 casts a new `name` from their graveyard with flashback, paid with `lands`; exactly `n`
/// abilities trigger. Nothing resolves yet.
pub fn flashback_n(
    t: &mut TestGame,
    p: PlayerId,
    name: &str,
    lands: &[&str],
    targets: &[Entity],
    n: usize,
) -> ObjectId {
    let c = t.graveyard(p, name);
    for l in lands {
        t.battlefield(p, l);
    }
    cast_card_as(t, p, c, CastMethod::Keyword(K::Flashback), targets, n)
}

/// Exiles a new `name` from the top of P0's library with Reckless Impulse ("Until the end of
/// your next turn, you may play those cards"), and adds the lands that pay for it.
pub fn impulse(t: &mut TestGame, name: &str) -> ObjectId {
    let c = t.library_top(P0, name);
    cast_resolve(t, P0, "Reckless Impulse", &[]);
    let c = t.g.current(c);
    assert_eq!(t.zone(c), Zone::Exile);
    for l in lands_for(name) {
        t.battlefield(P0, l);
    }
    c
}

/// Declares P0's attack with `attackers` on P1 (a new combat phase of the turn P0 is in) and
/// stops in the declare attackers step; exactly `n` abilities have triggered.
pub fn attack_n(t: &mut TestGame, attackers: &[ObjectId], n: usize) {
    let ap = t.g.turn.active;
    let dp = if ap == P0 { P1 } else { P0 };
    let v: Vec<_> = attackers.iter().map(|a| (*a, pl(dp))).collect();
    declare(t, &v);
    t.advance_to(ap, Step::DeclareAttackers);
    for a in attackers {
        assert!(t.g.is_attacking(*a), "{} attacks", t.obj_now(*a).chars.name);
    }
    stacked(t, n, "attackers were declared");
}

/// `attack_n`, then what triggered resolves (still in the declare attackers step).
pub fn attacks(t: &mut TestGame, attackers: &[ObjectId], n: usize) {
    attack_n(t, attackers, n);
    t.resolve_all();
}

/// Runs the current combat to its end.
pub fn end_combat(t: &mut TestGame) {
    let ap = t.g.turn.active;
    t.advance_to(ap, Step::EndOfCombat);
    t.resolve_all();
}

/// P0's `a` attacks P1, which tries to block it with `b`: whether that block was legal (it
/// happened). Combat ends.
pub fn could_block(t: &mut TestGame, a: ObjectId, b: ObjectId) -> bool {
    declare(t, &[(a, pl(P1))]);
    block(t, P1, &[(b, a)]);
    t.advance_to(P0, Step::DeclareAttackers);
    assert!(t.g.is_attacking(a), "it attacks");
    t.advance_to(P0, Step::DeclareBlockers);
    let r = t.g.is_blocking(b);
    end_combat(t);
    t.clear_answers();
    r
}

/// P0's `attackers` attack P1: for each, whether `b` could block it (it doesn't). Combat
/// ends.
pub fn blockable<const N: usize>(
    t: &mut TestGame,
    attackers: [ObjectId; N],
    b: ObjectId,
) -> [bool; N] {
    attack_n(t, &attackers, 0);
    t.advance_to(P0, Step::DeclareBlockers);
    let r = attackers.map(|a| super::vg4f_common::could_block(t, b, a));
    end_combat(t);
    r
}

/// Whether the active player's creatures could attack exactly like this in a combat phase
/// starting now, or in this one before attackers are declared (CR 508.1), all opponents being
/// defending players.
pub fn legal_attack(t: &mut TestGame, decl: &[(ObjectId, Entity)]) -> bool {
    use mtg_engine::combat::{attack_declaration_legal, attack_options, CombatState};
    t.g.recompute();
    let mut g = t.g.clone();
    if g.combat.is_none() {
        let ap = g.turn.active;
        g.combat = Some(CombatState {
            attacking_player: Some(ap),
            attacking_players: vec![ap],
            defending_players: g.opponents(ap),
            ..Default::default()
        });
    }
    let decl: Vec<_> = decl.iter().map(|(a, e)| (g.current(*a), *e)).collect();
    let options = attack_options(&g);
    attack_declaration_legal(&g, &options, &decl)
}

/// Keeps P0's next `n` scryed cards on the bottom: queues the answer for `cards`.
pub fn scry_away(t: &mut TestGame, cards: &[ObjectId]) {
    t.answer(
        P0,
        DecisionKind::Scry,
        Answer::Split(vec![], cards.to_vec()),
    );
}

/// Whether `id` is on the bottom of P0's library.
pub fn at_bottom(t: &TestGame, id: ObjectId) -> bool {
    let id = t.g.current(id);
    t.g.player(P0).library.first() == Some(&id)
}

/// Puts `n` +1/+1 counters on `id` (setup; what that triggers waits).
pub fn with_p1p1_on(t: &mut TestGame, id: ObjectId, n: u32) {
    t.g.add_counters(obj(id), "+1/+1", n, None);
    t.g.recompute();
}

/// `p` draws `k` cards; exactly `n` abilities trigger and resolve.
pub fn draws_n(t: &mut TestGame, p: PlayerId, k: u32, n: usize) {
    t.g.draw_cards(p, k);
    stacked(t, n, &format!("{p:?} drew {k}"));
    t.resolve_all();
}

/// `p` sacrifices `id`; exactly `n` abilities trigger and resolve.
pub fn sacs(t: &mut TestGame, p: PlayerId, id: ObjectId, n: usize) {
    let name = t.obj_now(id).chars.name.clone();
    t.g.sacrifice(id, p).expect("it was sacrificed");
    stacked(t, n, &format!("{p:?} sacrificed {name}"));
    t.resolve_all();
}

/// `p` casts Battlegrowth ("Put a +1/+1 counter on target creature") at `id`; exactly `n`
/// abilities trigger for the counter and resolve.
pub fn grows(t: &mut TestGame, p: PlayerId, id: ObjectId, n: usize) {
    cast_n(t, p, "Battlegrowth", &[obj(id)], 0);
    t.resolve();
    assert_eq!(t.stack_len(), n, "abilities triggered for {p:?}'s counter");
    t.resolve_all();
}

/// P0 attacks `dp` with `attackers`, unblocked; nothing triggers for the attack, and exactly
/// `n` abilities for the combat damage. They stay on the stack.
pub fn strikes(t: &mut TestGame, dp: PlayerId, attackers: &[ObjectId], n: usize) {
    let v: Vec<_> = attackers.iter().map(|a| (*a, pl(dp))).collect();
    declare(t, &v);
    t.advance_to(P0, Step::DeclareAttackers);
    for a in attackers {
        assert!(t.g.is_attacking(*a), "{} attacks", t.obj_now(*a).chars.name);
    }
    stacked(t, 0, "attackers were declared");
    let life = t.life(dp);
    t.advance_to(P0, Step::CombatDamage);
    assert!(t.life(dp) < life, "combat damage was dealt");
    stacked(t, n, "combat damage was dealt");
}

/// P0's `a` attacks P1 and `b` blocks it: no combat damage to a player, no ability triggers.
pub fn blocked_quietly(t: &mut TestGame, a: ObjectId, b: ObjectId) {
    let life = t.life(P1);
    declare(t, &[(a, pl(P1))]);
    block(t, P1, &[(b, a)]);
    t.advance_to(P0, Step::DeclareBlockers);
    assert!(t.g.is_blocking(b), "it blocks");
    t.resolve_all();
    t.advance_to(P0, Step::CombatDamage);
    assert_eq!(t.life(P1), life);
    stacked(t, 0, "no combat damage to a player");
    end_combat(t);
}

/// What `id` (not in combat) deals to P1: 1 noncombat damage; exactly `n` abilities trigger
/// and resolve.
pub fn pings_n(t: &mut TestGame, id: ObjectId, to: Entity, n: usize) {
    t.g.deal_damage(id, to, 1, false);
    stacked(t, n, "noncombat damage was dealt");
    t.resolve_all();
}

/// P1's `id` attacks P0 in P1's next turn; nothing triggers, for the attack or for the
/// combat damage it deals.
pub fn p1_strikes_quietly(t: &mut TestGame, id: ObjectId) {
    next_main(t, P1);
    attack_n(t, &[id], 0);
    let life = t.life(P0);
    t.advance_to(P1, Step::CombatDamage);
    assert!(t.life(P0) < life, "combat damage was dealt");
    stacked(t, 0, "an opponent's creature dealt combat damage");
    end_combat(t);
}

/// P1 attacks P0 with `id` in its next turn; no ability triggers for it.
pub fn p1_attacks_quietly(t: &mut TestGame, id: ObjectId) {
    next_main(t, P1);
    attack_n(t, &[id], 0);
    end_combat(t);
}

/// Queues P0's answers for "you may sacrifice ...": yes with that permanent, or no.
pub fn may_sac(t: &mut TestGame, what: Option<ObjectId>) {
    t.answer_yes(P0, what.is_some());
    if let Some(x) = what {
        t.answer_choose(P0, &[obj(x)]);
    }
}
