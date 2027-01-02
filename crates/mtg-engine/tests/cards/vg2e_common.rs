//! Helpers for the `vg2e_*` table-driven structure tests (work item verified-gap-2, chunk
//! E: activated structures that prevent damage, regenerate, counter spells or abilities, and
//! the rest — transform, can't block / can't be blocked, becomes a color or land type,
//! shuffle, put on top or bottom of a library, return from a graveyard, put a card from hand
//! onto the battlefield, switch power and toughness, goad, connive, earthbend, ... — that
//! alone kept a round-trip card from being verified). Each row names a real card, sets up a
//! game, uses that card's ability and asserts the result its Oracle text and the CR give,
//! with a decoy wherever a target restriction, a cost's filter or an activation restriction
//! could be wrong. The rows run with `vg1a_common::run_rows`, which names each failing
//! row's card.

#![allow(dead_code)]

pub use super::vg2d_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::testing::*;
pub use mtg_engine::turn::Step;
use mtg_engine::*;

/// What a player has been dealt so far as a number that grows with damage: the life `p`
/// lost from 20, the damage marked on a creature, or the loyalty a planeswalker lost from
/// `base` (its loyalty when the row began; pass 0 for anything else).
pub fn taken(t: &TestGame, e: Entity, base: i32) -> i32 {
    match e {
        Entity::Player(p) => 20 - t.life(p),
        Entity::Object(id) => {
            let o = t.obj_now(id);
            if o.chars.is(CardType::Planeswalker) {
                base - t.counters(id, "loyalty") as i32
            } else {
                o.damage as i32
            }
        }
    }
}

/// `src` deals `n` noncombat damage to `to`; returns how much was dealt (the life lost, the
/// damage marked, or the loyalty removed), measured before state-based actions are checked
/// (then they are).
pub fn deal(t: &mut TestGame, src: ObjectId, to: Entity, n: u32) -> i32 {
    let base = match to {
        Entity::Object(id) => t.counters(id, "loyalty") as i32,
        _ => 0,
    };
    let before = taken(t, to, base);
    t.g.deal_damage(src, to, n, false);
    t.g.flush_events();
    let after = taken(t, to, base);
    t.settle();
    after - before
}

/// Like `vg2a_common::chose_among`, for a `chosen` object that has since changed zones
/// (a sacrificed or discarded card, followed through its zone change, CR 400.7).
pub fn chose_among_moved(t: &TestGame, chosen: ObjectId, yes: &[ObjectId], no: &[ObjectId]) {
    let c = t
        .offered()
        .into_iter()
        .rev()
        .find_map(|(_, d)| match d {
            Decision::ChooseEntities { candidates, .. }
                if candidates.iter().any(|e| same_card(t, e, chosen)) =>
            {
                Some(candidates)
            }
            _ => None,
        })
        .expect("a choice offering it");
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

/// The candidates of the last target choice asked of `p` included every one of `yes` and
/// none of `no` (objects or players).
pub fn offers_e(t: &TestGame, p: PlayerId, yes: &[Entity], no: &[Entity]) {
    let c = offered(t, p);
    let name = |e: &Entity| match e {
        Entity::Object(id) => t.obj_now(*id).chars.name.to_string(),
        Entity::Player(q) => format!("{q:?}"),
    };
    for y in yes {
        assert!(c.contains(y), "{} offered", name(y));
    }
    for n in no {
        assert!(!c.contains(n), "{} not offered", name(n));
    }
}

/// The game of a "prevent the next N damage" row: the ability's source (its cost payable),
/// the player activating it, the target to shield, the other legal targets and the decoys
/// (not legal targets), all `Entity`s.
pub struct Shield {
    pub p: PlayerId,
    pub src: ObjectId,
    pub target: Entity,
    pub also: Vec<Entity>,
    pub decoys: Vec<Entity>,
}

/// A damage source of P1's: a vanilla 3/3 on the battlefield.
pub fn p1_source(t: &mut TestGame) -> ObjectId {
    t.battlefield(P1, "Hill Giant")
}

/// Whether damage can be dealt to `e`: a player, or a creature or planeswalker on the
/// battlefield (CR 120.3).
fn damageable(t: &TestGame, e: Entity) -> bool {
    match e {
        Entity::Player(_) => true,
        Entity::Object(id) => {
            let o = t.obj_now(id);
            t.on_battlefield(id) && (o.chars.is_creature() || o.chars.is(CardType::Planeswalker))
        }
    }
}

/// While a shield is up for `shielded`, 1 damage to each other damageable entity of
/// `others` is dealt in full: the shield protects only its recipient (CR 615.7).
pub fn others_unshielded(t: &mut TestGame, src: ObjectId, shielded: Entity, others: &[Entity]) {
    for e in others {
        if *e != shielded && damageable(t, *e) {
            assert_eq!(deal(t, src, *e, 1), 1, "{e:?} isn't shielded");
        }
    }
}

/// Checks "Prevent the next `n` damage that would be dealt to <target> this turn" (CR
/// 615.7): in a game `setup` builds, activating the ability containing `text` offers the
/// target and the others, none of the decoys; after it resolves, `n + 2` damage to the
/// target deals 2, and the next 3 deal 3 (the shield is used up). In another game, while
/// the shield is up, 1 damage to each of the other legal targets and the decoys (those that
/// can be dealt damage) is dealt in full, and the shield is gone on the next turn (CR
/// 514.2): 3 damage deals 3. Returns the first game, for the row's own checks (costs
/// paid, riders).
pub fn next_n(setup: fn(&mut TestGame) -> Shield, text: &str, n: u32) -> TestGame {
    let mut t = TestGame::new(2);
    let s = setup(&mut t);
    let dmg = p1_source(&mut t);
    act(&mut t, s.p, s.src, text, &[s.target]).expect("activating");
    t.resolve_all();
    let others: Vec<Entity> = s.also.iter().chain(&s.decoys).copied().collect();
    others_unshielded(&mut t, dmg, s.target, &others);
    next_turn(&mut t);
    assert_eq!(
        deal(&mut t, dmg, s.target, 3),
        3,
        "the shield ended with the turn"
    );
    let mut t = TestGame::new(2);
    let s = setup(&mut t);
    let dmg = p1_source(&mut t);
    act(&mut t, s.p, s.src, text, &[s.target]).expect("activating");
    let mut yes = vec![s.target];
    yes.extend(s.also.iter().copied());
    offers_e(&t, s.p, &yes, &s.decoys);
    t.resolve_all();
    assert_eq!(
        deal(&mut t, dmg, s.target, n + 2),
        2,
        "{n} of {} prevented",
        n + 2
    );
    assert_eq!(deal(&mut t, dmg, s.target, 3), 3, "the shield is used up");
    t
}

/// Like `next_n`, for an ability without a target that shields `s.target` ("to you", "to
/// this creature", "to enchanted creature"): the decoys are dealt damage in full while the
/// shield is still up (only the shielded one).
pub fn next_n_untargeted(setup: fn(&mut TestGame) -> Shield, text: &str, n: u32) {
    let mut t = TestGame::new(2);
    let s = setup(&mut t);
    let dmg = p1_source(&mut t);
    act(&mut t, s.p, s.src, text, &[]).expect("activating");
    t.resolve_all();
    others_unshielded(&mut t, dmg, s.target, &s.decoys);
    assert_eq!(
        deal(&mut t, dmg, s.target, n + 2),
        2,
        "{n} of {} prevented",
        n + 2
    );
    assert_eq!(deal(&mut t, dmg, s.target, 3), 3, "the shield is used up");
    let mut t = TestGame::new(2);
    let s = setup(&mut t);
    let dmg = p1_source(&mut t);
    act(&mut t, s.p, s.src, text, &[]).expect("activating");
    t.resolve_all();
    next_turn(&mut t);
    assert_eq!(
        deal(&mut t, dmg, s.target, 3),
        3,
        "the shield ended with the turn"
    );
}

/// The game of a "source of your choice" row: the ability's source (its cost payable), the
/// sources to be offered (`chosen` first, the one chosen) and not offered, and what the
/// shielded recipient is (`to`) with something else not shielded (`other`, damaged by the
/// chosen source; None when the shield covers any recipient).
pub struct Cop {
    pub src: ObjectId,
    pub chosen: ObjectId,
    pub also: Vec<ObjectId>,
    pub not: Vec<ObjectId>,
    pub to: Entity,
    pub other: Option<Entity>,
    pub targets: Vec<Entity>,
}

/// Checks "The next time a source of your choice would deal damage to <to> this turn,
/// prevent that damage" (CR 615.7, 609.7a): activating the ability containing `text` and
/// choosing `chosen` (the choice offered `also` and none of `not`); then another offered
/// source's damage to `to` is dealt; `chosen`'s 4 damage to `other` (if any) is dealt and
/// to `to` is prevented; its next 4 damage to `to` is dealt (only the next time). A second
/// game: the shield is gone on the next turn.
pub fn cop(setup: fn(&mut TestGame) -> Cop, text: &str) {
    let mut t = TestGame::new(2);
    let s = setup(&mut t);
    choose(&mut t, P0, &[s.chosen]);
    act(&mut t, P0, s.src, text, &s.targets).expect("activating");
    t.resolve_all();
    let mut yes = vec![s.chosen];
    yes.extend(s.also.iter().copied());
    chose_among(&t, s.chosen, &yes, &s.not);
    if let Some(a) = s.also.first() {
        assert_eq!(
            deal(&mut t, *a, s.to, 2),
            2,
            "another source isn't prevented"
        );
    }
    if let Some(o) = s.other {
        assert_eq!(deal(&mut t, s.chosen, o, 1), 1, "not to that recipient");
    }
    assert_eq!(deal(&mut t, s.chosen, s.to, 4), 0, "prevented");
    assert_eq!(deal(&mut t, s.chosen, s.to, 4), 4, "only the next time");
    let mut t = TestGame::new(2);
    let s = setup(&mut t);
    choose(&mut t, P0, &[s.chosen]);
    act(&mut t, P0, s.src, text, &s.targets).expect("activating");
    t.resolve_all();
    next_turn(&mut t);
    assert_eq!(
        deal(&mut t, s.chosen, s.to, 4),
        4,
        "the shield ended with the turn"
    );
}

/// P1 casts `name` (paid with the lands `vg1b_common::lands_for` names) with `targets`,
/// in P1's precombat main phase unless it's already P1's turn; returns the spell.
pub fn p1_casts(t: &mut TestGame, name: &str, targets: &[Entity]) -> ObjectId {
    if t.g.turn.active != P1 {
        t.set_step(P1, Step::PrecombatMain);
    }
    let c = super::vg1b_common::pay(t, P1, name);
    for e in targets {
        t.answer_targets(P1, &[*e]);
    }
    t.cast(P1, c).go()
}

/// Whether the stack holds `id`.
pub fn on_stack(t: &TestGame, id: ObjectId) -> bool {
    t.g.stack.contains(&id)
}

/// Whether `id` was put into combat and is still in it (attacking or blocking).
pub fn in_combat(t: &TestGame, id: ObjectId) -> bool {
    t.g.is_attacking(id) || t.g.is_blocking(id)
}

/// Gives `id` a regeneration shield of P1's (casting Regenerate).
pub fn p1_regenerates(t: &mut TestGame, id: ObjectId) {
    super::vg1b_common::cast_resolve(t, P1, "Regenerate", &[ob(id)]);
}

/// Destroys `id` (by no source; `no_regen` for "it can't be regenerated"); whether it left
/// the battlefield. Then state-based actions.
pub fn destroy(t: &mut TestGame, id: ObjectId, no_regen: bool) -> bool {
    t.g.destroy_all(vec![id], None, no_regen);
    t.g.flush_events();
    t.settle();
    !t.on_battlefield(id)
}

/// The game of a regeneration row: the player activating, the ability's source (its cost
/// payable), the permanent to regenerate (`who`), whether the ability targets it, the other
/// legal targets and the decoys not offered.
pub struct Regen {
    pub p: PlayerId,
    pub src: ObjectId,
    pub who: ObjectId,
    pub target: bool,
    pub also: Vec<ObjectId>,
    pub decoys: Vec<ObjectId>,
}

/// Checks a regeneration ability (CR 701.19a, 701.19c): in a game `setup` builds, the
/// creature attacks (if it's the active player's; then it's untapped again) and gets the
/// shield from the ability containing `text` (the target choice offered it and `also`, none
/// of the decoys); dealt lethal damage (CR 704.5g's destruction is what it replaces), it
/// stays on the battlefield tapped with its damage removed and is removed from combat;
/// destroyed again, it dies (one shield). Another game: the shield is gone on the next turn.
/// A third: the shield doesn't help against "it can't be regenerated". Returns the first
/// game, for the row's own checks.
pub fn regen(setup: fn(&mut TestGame) -> Regen, text: &str) -> TestGame {
    let mut t = TestGame::new(2);
    let s = setup(&mut t);
    let tg = if s.target { vec![ob(s.who)] } else { vec![] };
    act(&mut t, s.p, s.src, text, &tg).expect("activating");
    t.resolve_all();
    next_turn(&mut t);
    assert!(
        destroy(&mut t, s.who, false),
        "the shield ended with the turn"
    );
    let mut t = TestGame::new(2);
    let s = setup(&mut t);
    act(&mut t, s.p, s.src, text, &tg).expect("activating");
    t.resolve_all();
    assert!(destroy(&mut t, s.who, true), "it can't be regenerated");
    let mut t = TestGame::new(2);
    let s = setup(&mut t);
    let ctl = t.obj_now(s.who).controller;
    if ctl == t.g.turn.active && t.obj_now(s.who).chars.is_creature() {
        attacking(&mut t, &[s.who]);
        assert!(in_combat(&t, s.who), "attacking");
        // Untapped again, so that the regeneration's tapping shows.
        t.g.untap(s.who);
        t.g.recompute();
    }
    act(&mut t, s.p, s.src, text, &tg).expect("activating");
    if s.target {
        let mut yes = vec![s.who];
        yes.extend(s.also.iter().copied());
        offers(&t, s.p, &yes, &s.decoys);
    }
    t.resolve_all();
    assert!(!is_tapped(&t, s.who), "untapped before the shield is used");
    let src = p1_source(&mut t);
    let lethal = t.pt(s.who).1.max(1) as u32;
    hit(&mut t, src, ob(s.who), lethal);
    assert!(t.on_battlefield(s.who), "regenerated from lethal damage");
    assert!(t.obj_now(s.who).tapped, "tapped");
    assert_eq!(t.obj_now(s.who).damage, 0, "damage removed");
    assert!(!in_combat(&t, s.who), "removed from combat");
    assert!(destroy(&mut t, s.who, false), "one shield");
    t
}

/// The (min, max) of the "choose entities" decision asked of `p` most recently.
pub fn asked_bounds(t: &TestGame, p: PlayerId) -> (u32, u32) {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(q, d)| match d {
            Decision::ChooseEntities { min, max, .. } if q == p => Some((min, max)),
            _ => None,
        })
        .expect("a choice asked of the player")
}

/// The colors of `id` now, sorted.
pub fn colors_of(t: &TestGame, id: ObjectId) -> Vec<Color> {
    let mut cs: Vec<Color> = t.obj_now(id).chars.colors.iter().collect();
    cs.sort_by_key(|c| format!("{c:?}"));
    cs
}

/// The subtypes of `id` now, sorted.
pub fn subtypes_of(t: &TestGame, id: ObjectId) -> Vec<String> {
    let mut s: Vec<String> = t
        .obj_now(id)
        .chars
        .subtypes
        .iter()
        .map(|s| s.to_string())
        .collect();
    s.sort();
    s
}

/// The card types of `id` now, sorted by name.
pub fn types_of(t: &TestGame, id: ObjectId) -> Vec<CardType> {
    let mut s: Vec<CardType> = t.obj_now(id).chars.card_types.iter().collect();
    s.sort_by_key(|c| format!("{c:?}"));
    s
}

/// Resolves the stack, then moves on to the active player's end of combat step (the combat
/// damage is dealt) and checks state-based actions.
pub fn fight_out(t: &mut TestGame) {
    t.resolve_all();
    t.advance_to(t.g.turn.active, Step::EndOfCombat);
    t.settle();
}

/// Queues `p`'s answer to a "choose a color" option among the five colors.
pub fn pick_color(t: &mut TestGame, p: PlayerId, c: Color) {
    let i = Color::ALL.iter().position(|x| *x == c).expect("a color");
    t.answer(p, DecisionKind::Option, Answer::Index(i));
}

/// Queues `p`'s answer to a "choose a creature type" option.
pub fn pick_ctype(t: &mut TestGame, p: PlayerId, name: &str) {
    let i = mtg_engine::types::subtype_lists()
        .creature
        .iter()
        .position(|x| x == name)
        .expect("a creature type");
    t.answer(p, DecisionKind::Option, Answer::Index(i));
}

/// Queues `p`'s answer to a "choose a basic land type" option.
pub fn pick_land_type(t: &mut TestGame, p: PlayerId, name: &str) {
    let i = ["Plains", "Island", "Swamp", "Mountain", "Forest"]
        .iter()
        .position(|x| *x == name)
        .expect("a basic land type");
    t.answer(p, DecisionKind::Option, Answer::Index(i));
}

/// The options of the last "choose an option" decision asked of `p` with `prompt` in its
/// prompt.
pub fn options_prompted(t: &TestGame, p: PlayerId, prompt: &str) -> Vec<String> {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(q, d)| match d {
            Decision::ChooseOption {
                options,
                prompt: pr,
                ..
            } if q == p && pr.contains(prompt) => Some(options),
            _ => None,
        })
        .expect("an option choice")
}

/// The combat of an "all combat damage" row, on P0's turn: P0's Hill Giant attacks and is
/// blocked by P1's Grizzly Bears, P0's Craw Wurm attacks unblocked; stops in the declare
/// blockers step with P0 to act. Returns (giant, bears, wurm).
pub fn standard_combat(t: &mut TestGame) -> (ObjectId, ObjectId, ObjectId) {
    let giant = t.battlefield(P0, "Hill Giant");
    let wurm = t.battlefield(P0, "Craw Wurm");
    let bears = t.battlefield(P1, "Grizzly Bears");
    blocked(t, &[giant, wurm], &[(bears, giant)]);
    (giant, bears, wurm)
}

/// Checks "Prevent all combat damage that would be dealt this turn" (CR 615.1a, 510.2): in
/// a game `setup` builds (the ability's source, its cost payable on P0's turn), the ability
/// containing `text` activated in the declare blockers step of `standard_combat`: no combat
/// damage is dealt (nothing marked on the Giant or the Bears, P1 at 20); noncombat damage
/// still is. In another game, activated in the first main phase, the next turn's combat
/// damage is dealt (P1's unblocked Bears: P0 loses 2). Returns the first game.
pub fn prevents_all_combat(setup: fn(&mut TestGame) -> ObjectId, text: &str) -> TestGame {
    let mut t = TestGame::new(2);
    let src = setup(&mut t);
    act(&mut t, P0, src, text, &[]).expect("activating in the first main phase");
    t.resolve_all();
    next_turn(&mut t);
    t.set_step(P1, Step::PrecombatMain);
    let b = t.battlefield(P1, "Grizzly Bears");
    attacking_p1(&mut t, &[b]);
    fight_out(&mut t);
    assert_eq!(t.life(P0), 18, "the next turn's combat damage is dealt");
    let mut t = TestGame::new(2);
    let src = setup(&mut t);
    let (giant, bears, wurm) = standard_combat(&mut t);
    act(&mut t, P0, src, text, &[]).expect("activating");
    t.resolve_all();
    fight_out(&mut t);
    assert_eq!(marked(&t, giant), 0, "none to the attacker");
    assert_eq!(marked(&t, bears), 0, "none to the blocker");
    assert_eq!(t.life(P1), 20, "none to the player");
    assert_eq!(
        deal(&mut t, wurm, pl(P1), 2),
        2,
        "noncombat damage is dealt"
    );
    t
}

/// P1 attacks P0 with `attackers` (unblocked); stops in P1's declare blockers step.
pub fn attacking_p1(t: &mut TestGame, attackers: &[ObjectId]) {
    if t.g.turn.active != P1 {
        t.set_step(P1, Step::PrecombatMain);
    }
    let a: Vec<_> = attackers.iter().map(|id| (*id, pl(P0))).collect();
    declare(t, &a);
    t.advance_to(P1, Step::DeclareBlockers);
    t.resolve_all();
}

/// Asserts `id`'s characteristics now: power and toughness (None: not a creature), exactly
/// these colors, card types and subtypes, and these keywords.
pub fn chars_are(
    t: &TestGame,
    id: ObjectId,
    pt: Option<(i32, i32)>,
    colors: &[Color],
    types: &[CardType],
    subs: &[&str],
    kws: &[K],
) {
    let name = t.obj_now(id).chars.name.to_string();
    match pt {
        Some(pt) => {
            assert!(t.obj_now(id).chars.is_creature(), "{name} is a creature");
            assert_eq!(t.pt(id), pt, "{name}'s power and toughness");
        }
        None => assert!(
            !t.obj_now(id).chars.is_creature(),
            "{name} isn't a creature"
        ),
    }
    let mut want: Vec<Color> = colors.to_vec();
    want.sort_by_key(|c| format!("{c:?}"));
    assert_eq!(colors_of(t, id), want, "{name}'s colors");
    let mut want: Vec<CardType> = types.to_vec();
    want.sort_by_key(|c| format!("{c:?}"));
    assert_eq!(types_of(t, id), want, "{name}'s card types");
    let mut want: Vec<String> = subs.iter().map(|s| s.to_string()).collect();
    want.sort();
    assert_eq!(subtypes_of(t, id), want, "{name}'s subtypes");
    for k in kws {
        assert!(t.obj_now(id).has_keyword(*k), "{name} has {k:?}");
    }
}

/// The texts of `id`'s abilities now, lowercased.
pub fn ability_texts(t: &TestGame, id: ObjectId) -> Vec<String> {
    t.obj_now(id)
        .chars
        .abilities
        .iter()
        .map(|a| a.text.to_lowercase())
        .collect()
}
