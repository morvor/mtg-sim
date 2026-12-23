//! Helpers for the `vg4j_keywords_*` structure-coverage tests (item `verified-gap-4`):
//! triggered abilities that grant keywords (or control, or the ability to attack), first
//! half. Most cases count the abilities that trigger for an event exactly (a near miss:
//! none), check exactly which targets were offered, show in play what the granted keyword
//! does, and run the effect to its end.

#![allow(dead_code)]

pub use super::vg4f_common::{give, lore, tap, untap, visit};
pub use super::vg4h_common::*;

/// Whether `p` could target `id` with a new Shock now.
pub fn can_aim(t: &mut TestGame, p: PlayerId, id: ObjectId) -> bool {
    can_aim_at(t, p, obj(id))
}

/// Whether `p` could target `e` with a new Shock now ("Shock deals 2 damage to any target";
/// the spell then leaves the stack).
pub fn can_aim_at(t: &mut TestGame, p: PlayerId, e: Entity) -> bool {
    let s = pay(t, p, "Shock");
    let n = target_choices(t, p).len();
    t.cast(p, s).target(p).go();
    let c = target_choices(t, p);
    assert_eq!(c.len(), n + 1);
    let top = *t.g.stack.last().expect("the Shock");
    t.g.counter(top, None);
    t.g.turn.priority = Some(t.g.turn.active);
    c[n].contains(&e)
}

/// `id` can't be the target of its opponent `opp`'s spell, but can be its controller's.
#[track_caller]
pub fn is_hexproof(t: &mut TestGame, id: ObjectId, opp: PlayerId) {
    let me = t.obj_now(id).controller;
    assert!(!can_aim(t, opp, id), "hexproof: not an opponent's target");
    assert!(can_aim(t, me, id), "hexproof: its controller's target");
}

/// `id` survives being destroyed and lethal damage now.
#[track_caller]
pub fn cant_be_destroyed(t: &mut TestGame, id: ObjectId) {
    t.g.destroy(id, None);
    t.resolve_all();
    assert!(t.on_battlefield(id), "indestructible: not destroyed");
    let n = t.pt(id).1 as u32;
    let src = t.battlefield(P1, "Sol Ring");
    t.g.deal_damage(src, obj(id), n, false);
    t.resolve_all();
    assert!(t.on_battlefield(id), "indestructible: lethal damage");
    assert!(damage(t, id) >= n as i32);
}

/// P0's `a` attacks P1 and `b` blocks it: whether each survived the combat.
pub fn clash(t: &mut TestGame, a: ObjectId, b: ObjectId) -> (bool, bool) {
    combat(t, &[(a, pl(P1))], &[(b, a)]);
    (t.on_battlefield(a), t.on_battlefield(b))
}

/// P0's `a` attacks P1, `b` blocks it, and P0 would assign it `lethal` and the rest to P1:
/// the damage P1 is dealt (none if `a` hasn't trample).
pub fn tramples(t: &mut TestGame, a: ObjectId, b: ObjectId, lethal: i64) -> i32 {
    let life = t.life(P1);
    let rest = t.pt(a).0 as i64 - lethal;
    t.answer(
        P0,
        DecisionKind::Damage,
        Answer::Numbers(vec![lethal, rest]),
    );
    combat(t, &[(a, pl(P1))], &[(b, a)]);
    t.clear_answers();
    life - t.life(P1)
}

/// At the last block declaration, whether `b` was offered the block of `a`.
pub fn block_offered(t: &TestGame, b: ObjectId, a: ObjectId) -> bool {
    super::vg4f_common::could_block(t, b, a)
}

/// Turns the abilities of the top object of the stack away: it's countered (setup).
pub fn counter_top(t: &mut TestGame) {
    let top = *t.g.stack.last().expect("something on the stack");
    t.g.counter(top, None);
}

/// `id` leaves the battlefield for exile now, without anything resolving.
pub fn vanish(t: &mut TestGame, id: ObjectId) {
    let cur = t.g.current(id);
    t.g.move_object(cur, Zone::Exile, MoveCause::Effect, None);
    t.g.recompute();
}

/// Who controls `id`.
pub fn whose(t: &TestGame, id: ObjectId) -> PlayerId {
    t.obj_now(id).controller
}

/// Queues P0's choice of the option `i` (from 0).
pub fn pick(t: &mut TestGame, i: usize) {
    t.answer(P0, DecisionKind::Option, Answer::Index(i));
}

/// How many times a player was asked to choose an option.
pub fn options_asked(t: &TestGame) -> usize {
    t.asked()
        .iter()
        .filter(|(_, d)| matches!(d, Decision::ChooseOption { .. }))
        .count()
}

/// The index of `color` among the options of "the color of your choice" (WUBRG).
pub fn pick_color(t: &mut TestGame, color: &str) {
    let i = ["white", "blue", "black", "red", "green"]
        .iter()
        .position(|c| *c == color)
        .expect("a color");
    pick(t, i);
}

/// The last choice offered the five colors, and `color` was the one queued with
/// [`pick_color`].
#[track_caller]
pub fn five_colors(t: &TestGame) {
    let o: Vec<String> = last_options(t).iter().map(|s| s.to_lowercase()).collect();
    assert_eq!(o, ["white", "blue", "black", "red", "green"]);
}

/// Attackers having been declared: whether P1 could block exactly like this (CR 509.1).
pub fn legal_block(t: &mut TestGame, decl: &[(ObjectId, ObjectId)]) -> bool {
    use mtg_engine::combat::{block_declaration_legal, block_options};
    t.g.recompute();
    let options = block_options(&t.g, &[P1]);
    block_declaration_legal(&t.g, &options, decl)
}

/// Whether the Equipment or Aura `e` is attached to `to`.
pub fn attached(t: &TestGame, e: ObjectId, to: ObjectId) -> bool {
    t.obj_now(e).attached_to == Some(obj(t.g.current(to)))
}

/// Whether the active player's creatures could attack exactly like this in a combat phase
/// starting now (CR 508.1), all opponents being defending players.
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

/// P0 cycles a new `name`, its mana cost paid by lands already there; it's on the stack below
/// what triggered.
pub fn cycles_again(t: &mut TestGame, name: &str) {
    let c = t.hand(P0, name);
    act(t, P0, c, "cycling", &[]).expect("cycling");
    t.settle();
    assert!(t.in_graveyard(P0, name));
}
