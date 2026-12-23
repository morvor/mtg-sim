//! Structure-coverage tests (item `verified-gap-5`): static abilities that grant keywords,
//! abilities or restrictions, part B1 — abilities all Slivers have, flash permissions,
//! shroud and hexproof, monstrous and renowned creatures, and soulbond pairs — each alone
//! keeping a round-trip card from being verified. Each case checks the affected objects, a
//! decoy for every qualifier, what the granted ability does in play, and the end of the
//! effect. Also holds the helpers the other `vg5_static_keywords_b*` files share.

#![allow(dead_code)]

use super::structure_activated_2::act;
use super::vg5_common::*;
use mtg_engine::combat::{block_declaration_legal, block_options};
use mtg_engine::decision::{Action, Answer};
use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{subtype_lists, CardType};
use mtg_engine::*;

use KeywordKind as K;

// ---------------------------------------------------------------------------
// Helpers
// ---------------------------------------------------------------------------

/// Exiles `id` (its static abilities stop) and recomputes characteristics.
pub fn leaves(t: &mut TestGame, id: ObjectId) {
    let id = t.g.current(id);
    t.g.move_object(id, Zone::Exile, MoveCause::Effect, None);
    t.g.recompute();
}

/// Whether `id` has an activated ability whose text contains `text`.
pub fn has_act(t: &mut TestGame, id: ObjectId, text: &str) -> bool {
    acts(t, id, text) > 0
}

/// How many activated abilities whose text contains `text` `id` has.
pub fn acts(t: &mut TestGame, id: ObjectId, text: &str) -> usize {
    t.g.recompute();
    t.obj_now(id)
        .chars
        .abilities
        .iter()
        .filter(|a| {
            matches!(a.kind, mtg_engine::ability::AbilityKind::Activated(_))
                && a.text.to_lowercase().contains(&text.to_lowercase())
        })
        .count()
}

/// The amount of mana of type `ty` in `p`'s pool, and the total.
pub fn pool(t: &TestGame, p: PlayerId, ty: ManaType) -> (usize, usize) {
    let m = &t.g.player(p).mana_pool;
    (m.count(ty), m.total())
}

/// Whether `p` is offered casting `card` (by `method`) now.
pub fn can_cast_by(t: &mut TestGame, p: PlayerId, card: ObjectId, method: CastMethod) -> bool {
    t.g.turn.priority = Some(p);
    let card = t.g.current(card);
    t.g.legal_actions(p)
        .iter()
        .any(|a| matches!(a, Action::Cast { card: c, method: m } if *c == card && *m == method))
}

/// Whether `p` is offered casting `card` normally now.
pub fn can_cast(t: &mut TestGame, p: PlayerId, card: ObjectId) -> bool {
    can_cast_by(t, p, card, CastMethod::Normal)
}

/// The permanents `p` could target with a spell ("target permanent"): `p` casts a Boomerang
/// (paid with Islands added for it), and the spell is then exiled.
pub fn spell_targets(t: &mut TestGame, p: PlayerId) -> Vec<Entity> {
    let c = pay(t, p, "Boomerang");
    let island = *t.g.battlefield.last().expect("an Island");
    let s = t.cast(p, c).target(island).go();
    t.g.move_object(s, Zone::Exile, MoveCause::Effect, None);
    target_choices(t, p).pop().expect("a target choice")
}

/// The artifacts, creatures and lands `p` could target with an ability: `p` activates an
/// Icy Manipulator, and it and its ability are then removed.
pub fn ability_targets(t: &mut TestGame, p: PlayerId) -> Vec<Entity> {
    let icy = t.battlefield(p, "Icy Manipulator");
    let w = t.battlefield(p, "Wastes");
    let land = t.battlefield(p, "Wastes");
    act(t, p, icy, "tap target", &[obj(land)]).expect("Icy Manipulator");
    t.resolve_all();
    leaves(t, icy);
    leaves(t, w);
    leaves(t, land);
    target_choices(t, p).pop().expect("a target choice")
}

/// Asserts that `p` can target every permanent of `yes` and none of `no`, with a spell and
/// with an ability.
pub fn targetable(t: &mut TestGame, p: PlayerId, yes: &[ObjectId], no: &[ObjectId]) {
    for (how, o) in [
        ("spell", spell_targets(t, p)),
        ("ability", ability_targets(t, p)),
    ] {
        for id in yes {
            let n = t.obj_now(*id).chars.name.clone();
            assert!(o.contains(&obj(*id)), "{p:?}'s {how} can target {n}");
        }
        for id in no {
            let n = t.obj_now(*id).chars.name.clone();
            assert!(!o.contains(&obj(*id)), "{p:?}'s {how} can't target {n}");
        }
    }
}

/// P0 attacks P1 with `a`, blocked as `blocks` says; stops in the declare blockers step with
/// its triggers resolved.
#[track_caller]
pub fn to_blocks(t: &mut TestGame, a: &[ObjectId], blocks: &[(ObjectId, ObjectId)]) {
    let atk: Vec<_> = a.iter().map(|c| (*c, pl(P1))).collect();
    declare(t, &atk);
    block(t, P1, blocks);
    let turn = t.g.turn.number;
    t.advance_to(P0, Step::DeclareBlockers);
    assert_eq!(t.g.turn.number, turn, "it attacks this turn");
    t.resolve_all();
}

/// Whether the blocks `decl` (blocker, attacker) would be a legal declaration for `dp`, in
/// the declare attackers step.
pub fn legal_blocks(t: &mut TestGame, dp: PlayerId, decl: &[(ObjectId, ObjectId)]) -> bool {
    t.g.recompute();
    let o = block_options(&t.g, &[dp]);
    block_declaration_legal(&t.g, &o, decl)
}

/// Runs the rest of the combat phase.
pub fn finish_combat(t: &mut TestGame) {
    let ap = t.g.turn.active;
    t.advance_to(ap, Step::EndOfCombat);
    t.resolve_all();
    t.clear_answers();
}

/// Moves to P0's next turn (its upkeep), when creatures that came under P0's control this
/// turn can attack.
pub fn p0_next_turn(t: &mut TestGame) {
    if t.g.turn.active == P0 {
        next_turn(t);
    }
    t.advance_to(P0, Step::Upkeep);
    t.g.recompute();
}

/// Queues `p`'s choice of the color `ty` ("any color", "choose a color").
pub fn pick_color(t: &mut TestGame, p: PlayerId, ty: ManaType) {
    use ManaType::*;
    let i = [W, U, B, R, G].iter().position(|x| *x == ty).unwrap();
    t.answer(p, DecisionKind::Option, Answer::Index(i));
}

/// Queues `p`'s choice of the creature type `s`.
pub fn pick_type(t: &mut TestGame, p: PlayerId, s: &str) {
    let i = subtype_lists()
        .creature
        .iter()
        .position(|x| x == s)
        .expect("a creature type");
    t.answer(p, DecisionKind::Option, Answer::Index(i));
}

/// Marks `id` as its owner's commander.
pub fn commander(t: &mut TestGame, id: ObjectId) {
    t.g.objects[id.0 as usize].is_commander = true;
    t.g.dirty = true;
    t.g.recompute();
}

/// Taps `id` for the granted mana ability with `text`, expecting exactly `n` more mana,
/// all of type `ty`, at once (it's a mana ability), for `p`, who alone can activate it.
pub fn taps_for(t: &mut TestGame, p: PlayerId, id: ObjectId, text: &str, ty: ManaType, n: usize) {
    let q = if p == P0 { P1 } else { P0 };
    assert!(act(t, q, id, text, &[]).is_err(), "not {q:?}'s");
    let before = pool(t, p, ty);
    let theirs = pool(t, q, ty);
    let stack = t.stack_len();
    act(t, p, id, text, &[]).expect("the mana ability");
    assert_eq!(pool(t, p, ty), (before.0 + n, before.1 + n), "mana added");
    assert_eq!(pool(t, q, ty), theirs, "none for {q:?}");
    assert_eq!(t.stack_len(), stack, "a mana ability doesn't use the stack");
}

/// The ruling the four Slivers below share: a Sliver that stops being one loses the ability
/// it grants, and goes on granting it to others.
fn stops_being_a_sliver(t: &mut TestGame, lord: ObjectId, other: ObjectId, text: &str) {
    let mask = on(t, "Mistform Mask", lord);
    t.battlefield(P0, "Wastes");
    pick_type(t, P0, "Elf");
    act(t, P0, mask, "creature type of your choice", &[]).expect("Mistform Mask");
    t.resolve_all();
    assert!(!t.obj_now(lord).chars.has_subtype("Sliver"), "now an Elf");
    assert!(!has_act(t, lord, text), "no longer a Sliver itself");
    assert!(has_act(t, other, text), "other Slivers still have it");
    leaves(t, mask);
}

// ---------------------------------------------------------------------------
// Slivers
// ---------------------------------------------------------------------------

#[test]
fn static_keywords_all_slivers_have() {
    cr!("604.2", "613.1f", "611.3a", "602.5a", "605.1a", "701.19a", "701.26a");
    cases(&[
        // "All Slivers have '{2}, {T}: Regenerate target Sliver.'"
        ("Poultice Sliver", |t, n| {
            let p = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Metallic Sliver");
            let theirs = t.battlefield(P1, "Metallic Sliver");
            let shifter = t.battlefield(P0, "Woodland Changeling");
            let bear = t.battlefield(P0, "Grizzly Bears");
            let sick = t.battlefield_sick(P0, "Metallic Sliver");
            for s in [p, mine, theirs, shifter] {
                assert!(has_act(t, s, "regenerate"));
            }
            assert!(!has_act(t, bear, "regenerate"), "not a Sliver");
            t.battlefield(P0, "Wastes");
            assert!(act(t, P0, mine, "regenerate", &[obj(p)]).is_err(), "{{2}}");
            t.clear_answers();
            t.battlefield(P0, "Wastes");
            assert!(
                act(t, P0, sick, "regenerate", &[obj(p)]).is_err(),
                "a summoning-sick Sliver can't pay {{T}}"
            );
            t.clear_answers();
            act(t, P0, mine, "regenerate", &[obj(p)]).unwrap();
            offers(
                t,
                &[obj(p), obj(mine), obj(theirs), obj(shifter)],
                &[obj(bear), pl(P0)],
            );
            assert!(tapped(t, mine) && untapped(t, P0, "Wastes") == 0, "paid");
            t.resolve_all();
            t.g.deal_damage(bear, obj(p), 1, false);
            assert!(!tapped(t, p));
            kill(t, p);
            assert!(t.on_battlefield(p) && tapped(t, p), "regenerated");
            assert_eq!(damage(t, p), 0, "all damage is removed");
            kill(t, bear);
            assert!(!t.on_battlefield(bear), "not the target");
            // An opponent's Sliver has the ability too, for its controller.
            t.lands(P1, "Wastes", 2);
            t.g.untap(mine);
            let e = act(t, P1, mine, "regenerate", &[obj(theirs)]);
            assert!(e.is_err(), "P0's Sliver");
            t.clear_answers();
            act(t, P1, theirs, "regenerate", &[obj(theirs)]).unwrap();
            t.resolve_all();
            kill(t, theirs);
            assert!(t.on_battlefield(theirs) && tapped(t, theirs));
            kill(t, theirs);
            assert!(!t.on_battlefield(theirs), "one shield, one regeneration");
            ruling!(
                "Poultice Sliver",
                "If the creature type of a Sliver changes so it's no longer a Sliver, it will no longer be affected by its own ability. Its ability will continue to affect other Sliver creatures."
            );
            stops_being_a_sliver(t, p, mine, "regenerate");
            kill(t, p);
            assert!(!t.on_battlefield(p), "its shield was used up");
            assert!(!has_act(t, mine, "regenerate"), "Poultice Sliver left");
        }),
        // "All Slivers have 'Sacrifice this permanent: Add {B}{B}.'"
        ("Basal Sliver", |t, n| {
            let b = t.battlefield(P0, n);
            let mine = t.battlefield_sick(P0, "Metallic Sliver");
            let keeps = t.battlefield(P0, "Metallic Sliver");
            let theirs = t.battlefield(P1, "Metallic Sliver");
            let bear = t.battlefield(P0, "Grizzly Bears");
            assert!(has_act(t, b, "sacrifice") && !has_act(t, bear, "sacrifice"));
            // No {T} in the cost: a tapped, summoning-sick Sliver can do it.
            t.g.tap(mine);
            taps_for(t, P0, mine, "sacrifice", ManaType::B, 2);
            assert_eq!(t.zone(mine), Zone::Graveyard(P0), "sacrificed");
            taps_for(t, P1, theirs, "sacrifice", ManaType::B, 2);
            assert_eq!(t.zone(theirs), Zone::Graveyard(P1), "P1's own Sliver");
            assert_eq!(pool(t, P0, ManaType::B), (2, 2), "P0 got nothing more");
            ruling!(
                "Basal Sliver",
                "If the creature type of a Sliver changes so it’s no longer a Sliver, it will no longer be affected by its own ability. Its ability will continue to affect other Sliver creatures."
            );
            stops_being_a_sliver(t, b, keeps, "sacrifice");
            leaves(t, b);
            assert!(!has_act(t, keeps, "sacrifice"), "Basal Sliver left");
        }),
        // "All Slivers have '{T}: Add one mana of any color.'"
        ("Gemhide Sliver", |t, n| {
            use ManaType::{B, G, R, U, W};
            let g = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Metallic Sliver");
            let sick = t.battlefield_sick(P0, "Metallic Sliver");
            let theirs = t.battlefield(P1, "Metallic Sliver");
            let bear = t.battlefield(P0, "Grizzly Bears");
            assert!(!has_act(t, bear, "any color"));
            for c in [W, U, B, R, G] {
                t.g.untap(mine);
                pick_color(t, P0, c);
                taps_for(t, P0, mine, "any color", c, 1);
                assert!(tapped(t, mine));
            }
            assert!(act(t, P0, mine, "any color", &[]).is_err(), "tapped");
            assert!(act(t, P0, sick, "any color", &[]).is_err(), "sick");
            pick_color(t, P0, U);
            taps_for(t, P0, g, "any color", U, 1);
            pick_color(t, P1, R);
            taps_for(t, P1, theirs, "any color", R, 1);
            ruling!(
                "Gemhide Sliver",
                "If the creature type of a Sliver changes so it's no longer a Sliver, it will no longer be affected by its own ability. Its ability will continue to affect other Sliver creatures."
            );
            stops_being_a_sliver(t, g, mine, "any color");
            leaves(t, g);
            assert!(!has_act(t, mine, "any color"), "Gemhide Sliver left");
        }),
        // "All Slivers have '{T}: Regenerate target Sliver.'"
        ("Crypt Sliver", |t, n| {
            let c = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Metallic Sliver");
            let sick = t.battlefield_sick(P0, "Metallic Sliver");
            let theirs = t.battlefield(P1, "Metallic Sliver");
            let bear = t.battlefield(P0, "Grizzly Bears");
            assert!(!has_act(t, bear, "regenerate"));
            assert!(act(t, P0, sick, "regenerate", &[obj(c)]).is_err(), "sick");
            t.clear_answers();
            let e = act(t, P1, mine, "regenerate", &[obj(c)]);
            assert!(e.is_err(), "P0's Sliver");
            t.clear_answers();
            act(t, P0, mine, "regenerate", &[obj(c)]).unwrap();
            offers(
                t,
                &[obj(c), obj(mine), obj(theirs)],
                &[obj(bear), pl(P0), pl(P1)],
            );
            assert!(tapped(t, mine), "{{T}}, no mana");
            t.resolve_all();
            kill(t, c);
            assert!(t.on_battlefield(c) && tapped(t, c), "regenerated");
            // P1's Sliver can save itself.
            act(t, P1, theirs, "regenerate", &[obj(theirs)]).unwrap();
            t.resolve_all();
            kill(t, theirs);
            assert!(t.on_battlefield(theirs));
            kill(t, mine);
            assert!(!t.on_battlefield(mine), "only the target is regenerated");
            ruling!(
                "Crypt Sliver",
                "If the creature type of a Sliver changes so it’s no longer a Sliver, it will no longer be affected by its own ability. Its ability will continue to affect other Sliver creatures."
            );
            stops_being_a_sliver(t, c, sick, "regenerate");
            kill(t, c);
            assert!(!t.on_battlefield(c), "its shield was used up");
            assert!(!has_act(t, sick, "regenerate"), "Crypt Sliver left");
        }),
        // "All Slivers have '{T}: Tap target permanent.'"
        ("Telekinetic Sliver", |t, n| {
            let k = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Metallic Sliver");
            let sick = t.battlefield_sick(P0, "Metallic Sliver");
            let theirs = t.battlefield(P1, "Metallic Sliver");
            let bear = t.battlefield(P1, "Grizzly Bears");
            let land = t.battlefield(P1, "Forest");
            let ench = t.battlefield(P1, "Glorious Anthem");
            let mine_land = t.battlefield(P0, "Forest");
            assert!(!has_act(t, bear, "tap target"));
            assert!(act(t, P0, sick, "tap target", &[obj(land)]).is_err());
            t.clear_answers();
            let e = act(t, P1, mine, "tap target", &[obj(ench)]);
            assert!(e.is_err(), "P0's Sliver");
            t.clear_answers();
            act(t, P0, mine, "tap target", &[obj(ench)]).unwrap();
            // Any permanent, but only permanents.
            offers(
                t,
                &[
                    obj(k),
                    obj(theirs),
                    obj(bear),
                    obj(land),
                    obj(ench),
                    obj(mine_land),
                ],
                &[pl(P0), pl(P1)],
            );
            assert!(tapped(t, mine) && !tapped(t, ench));
            t.resolve_all();
            assert!(tapped(t, ench) && !tapped(t, land), "only the target");
            act(t, P1, theirs, "tap target", &[obj(k)]).unwrap();
            t.resolve_all();
            assert!(tapped(t, theirs) && tapped(t, k), "P1's Sliver can too");
            ruling!(
                "Telekinetic Sliver",
                "If the creature type of a Sliver changes so it’s no longer a Sliver, it will no longer be affected by its own ability. Its ability will continue to affect other Sliver creatures."
            );
            stops_being_a_sliver(t, k, mine, "tap target");
            leaves(t, k);
            assert!(!has_act(t, mine, "tap target"), "Telekinetic Sliver left");
        }),
    ]);
}

// ---------------------------------------------------------------------------
// "as though they had flash"
// ---------------------------------------------------------------------------

/// Cards of `p`'s hand of each kind of spell a timing permission can tell apart, with five
/// Forests to cast any of them: creature, enchantment, artifact, sorcery.
fn spells(t: &mut TestGame, p: PlayerId) -> [ObjectId; 4] {
    t.lands(p, "Forest", 5);
    [
        "Grizzly Bears",
        "Exploration",
        "Mind Stone",
        "Rampant Growth",
    ]
    .map(|n| t.hand(p, n))
}

/// Asserts which of `s` (creature, enchantment, artifact, sorcery) `p` may cast now.
fn castable(t: &mut TestGame, p: PlayerId, s: &[ObjectId; 4], yes: [bool; 4], when: &str) {
    let got = s.map(|c| can_cast(t, p, c));
    assert_eq!(
        got, yes,
        "{p:?}'s creature, enchantment, artifact, sorcery: {when}"
    );
}

#[test]
fn static_keywords_as_though_they_had_flash() {
    cr!("601.3", "609.4", "702.8a", "611.3a", "307.1");
    cases(&[
        // "Any player may cast creature and enchantment spells as though they had flash."
        ("Vernal Equinox", |t, n| {
            let e = t.battlefield(P0, n);
            let mine = spells(t, P0);
            let theirs = spells(t, P1);
            castable(t, P0, &mine, [true; 4], "P0's main phase");
            castable(t, P1, &theirs, [true, true, false, false], "P0's turn");
            t.cast(P1, theirs[0]).go();
            // With a spell on the stack.
            castable(t, P0, &mine, [true, true, false, false], "a full stack");
            t.cast(P0, mine[1]).go();
            t.resolve_all();
            assert!(t.on_battlefield(theirs[0]) && t.on_battlefield(mine[1]));
            t.set_step(P1, Step::Upkeep);
            castable(t, P0, &mine, [true, false, false, false], "P1's upkeep");
            // (Its first Exploration is on the battlefield.)
            let second = t.hand(P0, "Exploration");
            assert!(can_cast(t, P0, second));
            leaves(t, e);
            castable(t, P0, &mine, [false; 4], "without Vernal Equinox");
            assert!(!can_cast(t, P0, second));
        }),
        // "As long as Quicksilver is tapped, you may cast spells as though they had flash."
        ("Quicksilver, Speedster", |t, n| {
            let q = t.battlefield(P0, n);
            let mine = spells(t, P0);
            let theirs = spells(t, P1);
            let land = t.hand(P0, "Forest");
            t.set_step(P0, Step::Upkeep);
            castable(t, P0, &mine, [false; 4], "Quicksilver untapped");
            // Attacking taps Quicksilver.
            declared(t, &[q]);
            assert!(tapped(t, q));
            castable(t, P0, &mine, [true; 4], "Quicksilver tapped");
            castable(t, P1, &theirs, [false; 4], "only P0");
            assert!(t.play_land(P0, land).is_err(), "a land isn't a spell");
            t.cast(P0, mine[3]).go();
            t.cast(P0, mine[0]).go();
            t.resolve_all();
            assert!(t.on_battlefield(mine[0]) && t.in_graveyard(P0, "Rampant Growth"));
            // On another player's turn too, until Quicksilver untaps.
            t.lands(P0, "Forest", 2);
            t.set_step(P1, Step::Upkeep);
            // (The Bears and the Rampant Growth were cast.)
            castable(t, P0, &mine, [false, true, true, false], "P1's upkeep");
            t.g.untap(q);
            castable(t, P0, &mine, [false; 4], "untapped again");
        }),
        // "Cosmic Awareness — As long as an opponent has cast a spell this turn, you may cast
        // spells as though they had flash."
        ("Captain Mar-Vell, Space-Born", |t, n| {
            *t = TestGame::new(3);
            let c = t.battlefield(P0, n);
            let mine = spells(t, P0);
            let theirs = spells(t, P1);
            t.lands(P0, "Mountain", 1);
            t.set_step(P1, Step::PrecombatMain);
            castable(t, P0, &mine, [false; 4], "no spell cast");
            let shock = t.hand(P0, "Shock");
            t.cast(P0, shock).target(P1).go();
            castable(t, P0, &mine, [false; 4], "only P0 cast a spell");
            t.resolve_all();
            let bears = t.cast(P1, theirs[0]).go();
            castable(t, P0, &mine, [true; 4], "P1 cast a spell");
            castable(t, P1, &theirs, [false; 4], "only for P0");
            t.resolve_all();
            assert!(!t.g.stack.contains(&bears));
            castable(t, P0, &mine, [true; 4], "it has resolved");
            t.cast(P0, mine[2]).go();
            t.resolve_all();
            assert!(t.on_battlefield(mine[2]));
            leaves(t, c);
            castable(t, P0, &mine, [false; 4], "without Mar-Vell");
            t.battlefield(P0, n);
            // In another turn it takes another spell; any opponent's will do.
            t.advance_to(P2, Step::Upkeep);
            castable(t, P0, &mine, [false; 4], "a new turn");
            t.lands(P2, "Mountain", 1);
            let shock = t.hand(P2, "Shock");
            t.cast(P2, shock).target(P1).go();
            // (The Mind Stone is on the battlefield.)
            castable(t, P0, &mine, [true, true, false, true], "P2 cast a spell");
        }),
    ]);
}

// ---------------------------------------------------------------------------
// Shroud, hexproof, protection
// ---------------------------------------------------------------------------

#[test]
fn static_keywords_conditional_shroud_hexproof_protection() {
    cr!("702.18a", "702.11b", "702.16b", "702.16d", "702.16e", "611.3a", "608.2b");
    cases(&[
        // "Metalcraft — Artifacts you control have shroud as long as you control three or more
        // artifacts."
        ("Indomitable Archangel", |t, n| {
            let a = t.battlefield(P0, n);
            let ring = t.battlefield(P0, "Sol Ring");
            let land = t.battlefield(P0, "Seat of the Synod");
            let theirs = t.battlefield(P1, "Sol Ring");
            t.battlefield(P1, "Metallic Sliver");
            targetable(t, P1, &[a, ring, land, theirs], &[]);
            // The third artifact.
            let third = t.battlefield(P0, "Metallic Sliver");
            targetable(t, P1, &[a, theirs], &[ring, land, third]);
            assert!(!spell_targets(t, P0).contains(&obj(ring)), "not even P0");
            assert!(
                kw(t, third, K::Shroud) && !kw(t, a, K::Shroud),
                "artifacts, not the Archangel"
            );
            leaves(t, third);
            targetable(t, P1, &[ring, land], &[]);
            let fourth = t.battlefield(P0, "Ornithopter");
            assert!(kw(t, ring, K::Shroud) && kw(t, fourth, K::Shroud));
            t.battlefield(P0, "Ornithopter");
            assert!(kw(t, ring, K::Shroud), "four artifacts");
            leaves(t, a);
            assert!(!kw(t, ring, K::Shroud), "the Archangel left");
        }),
        // "Flash. Enchant creature you control. As long as this Aura entered this turn,
        // enchanted creature has hexproof. Enchanted creature gets +1/+1."
        ("Shardmage's Rescue", |t, n| {
            let b = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Grizzly Bears");
            t.advance_to(P1, Step::PrecombatMain);
            t.lands(P1, "Mountain", 1);
            let bolt = t.hand(P1, "Lightning Bolt");
            t.cast(P1, bolt).target(b).go();
            // In response, P0 protects the Bears: the Bolt has no legal target left.
            let r = cast_top(t, n, b);
            assert_eq!((pt(t, b), pt(t, other)), ((3, 3), (2, 2)));
            t.resolve_all();
            assert!(t.in_graveyard(P1, "Lightning Bolt"));
            assert_eq!(damage(t, b), 0, "the Bolt didn't resolve");
            targetable(t, P1, &[other], &[b]);
            assert!(spell_targets(t, P1).contains(&obj(r)), "not the Aura");
            targetable(t, P0, &[b, other], &[]);
            // Next turn it's only +1/+1.
            t.advance_to(P0, Step::Upkeep);
            targetable(t, P1, &[b], &[]);
            assert_eq!(pt(t, b), (3, 3));
            // The Aura, not the creature, has to have entered this turn.
            let late = t.battlefield(P0, "Grizzly Bears");
            assert!(t.g.attach(r, obj(late)));
            assert!(!kw(t, late, K::Hexproof), "it entered last turn");
        }),
        // "As long as this creature is untapped, it has protection from artifacts and from
        // each color."
        ("Pristine Angel", |t, n| {
            let a = t.battlefield(P0, n);
            // Another creature gets nothing, and whether it's tapped doesn't matter.
            let other = t.battlefield(P0, "Hill Giant");
            t.g.tap(other);
            assert!(kw(t, a, K::Protection) && !kw(t, other, K::Protection));
            let can = |t: &mut TestGame, p: PlayerId, spell: &str| {
                let c = pay(t, p, spell);
                let decoy = t.battlefield(p, "Hill Giant");
                let s = t.cast(p, c).target(decoy).go();
                t.g.move_object(s, Zone::Exile, MoveCause::Effect, None);
                leaves(t, decoy);
                target_choices(t, p).pop().unwrap().contains(&obj(a))
            };
            let colored = [
                "Swords to Plowshares",
                "Unsummon",
                "Tragic Slip",
                "Shock",
                "Giant Growth",
            ];
            for s in colored {
                assert!(!can(t, P1, s), "protection from {s}'s color");
            }
            for s in colored {
                assert!(!can(t, P0, s), "P0's {s} too: not hexproof");
            }
            // A colorless spell that isn't an artifact can target it.
            assert!(can(t, P1, "Spatial Contortion"));
            assert!(!ability_targets(t, P1).contains(&obj(a)), "from artifacts");
            let bonesplitter = t.battlefield(P0, "Bonesplitter");
            assert!(!t.g.attach(bonesplitter, obj(a)), "can't be equipped");
            // It blocks a red creature without being dealt damage.
            t.advance_to(P1, Step::Upkeep);
            let giant = t.battlefield(P1, "Hill Giant");
            t.attack(&[(giant, pl(P0))], &[(a, giant)]);
            t.resolve_all();
            assert!(!t.on_battlefield(giant), "4 damage to a 3/3");
            assert_eq!((damage(t, a), t.life(P0)), (0, 20));
            // Tapped, it has no protection.
            t.g.tap(a);
            t.g.untap(other);
            for s in colored {
                assert!(can(t, P1, s), "tapped: {s}");
            }
            assert!(ability_targets(t, P1).contains(&obj(a)));
            assert!(t.g.attach(bonesplitter, obj(a)));
            assert_eq!(pt(t, a), (6, 4));
            // "Whenever you cast a spell, you may untap this creature." Untapping, it sheds
            // the Equipment.
            t.set_step(P0, Step::PrecombatMain);
            for untap in [false, true] {
                assert!(tapped(t, a));
                t.answer_yes(P0, untap);
                cast_resolve(t, P0, "Divination", &[]);
                assert_eq!(tapped(t, a), !untap);
            }
            assert_eq!(t.obj_now(bonesplitter).attached_to, None);
            assert!(t.on_battlefield(bonesplitter));
        }),
        // "As long as this creature is untapped, noncreature artifacts have shroud."
        ("Spectral Guardian", |t, n| {
            let g = t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Sol Ring");
            let theirs = t.battlefield(P1, "Sol Ring");
            let golem = t.battlefield(P0, "Metallic Sliver");
            let forest = t.battlefield(P0, "Forest");
            let other = t.battlefield(P0, "Hill Giant");
            t.g.tap(other);
            for p in [P0, P1] {
                targetable(t, p, &[g, golem, forest], &[mine, theirs]);
            }
            t.g.tap(g);
            t.g.untap(other);
            for p in [P0, P1] {
                targetable(t, p, &[g, golem, forest, mine, theirs], &[]);
            }
            t.g.untap(g);
            assert!(kw(t, mine, K::Shroud) && kw(t, theirs, K::Shroud));
            leaves(t, g);
            assert!(!kw(t, mine, K::Shroud) && !kw(t, theirs, K::Shroud));
        }),
    ]);
}

/// Casts the Aura `name` from P0's hand on `to` in response to what's on the stack, and
/// resolves only it.
fn cast_top(t: &mut TestGame, name: &str, to: ObjectId) -> ObjectId {
    let c = pay(t, P0, name);
    t.cast(P0, c).target(to).go();
    t.resolve();
    let c = t.g.current(c);
    assert_eq!(t.obj_now(c).attached_to, Some(obj(to)));
    c
}

// ---------------------------------------------------------------------------
// Station, modified, monstrous, renowned
// ---------------------------------------------------------------------------

#[test]
fn static_keywords_station_modified_monstrous_renowned() {
    cr!("722.2b", "702.184a", "700.9", "701.37a", "701.37b", "702.112a", "702.20b", "611.3a");
    cases(&[
        // "9+ | Flying, vigilance" (4/4)
        ("Synthesizer Labship", |t, n| {
            let s = t.battlefield(P0, n);
            let giant = t.battlefield(P0, "Hill Giant");
            let goblin = t.battlefield(P0, "Raging Goblin");
            let walker = t.battlefield(P0, "Grizzly Bears");
            let ground = t.battlefield(P1, "Grizzly Bears");
            let drake = t.battlefield(P1, "Wind Drake");
            t.g.add_counters(obj(s), "charge", 5, None);
            let station = |t: &mut TestGame, by: ObjectId| {
                t.answer_choose(P0, &[obj(by)]);
                t.activate(P0, s, 0, &[]).expect("station");
                assert!(tapped(t, by));
                t.resolve_all();
            };
            station(t, giant);
            assert_eq!(t.counters(s, "charge"), 8);
            assert!(!is_a(t, s, CardType::Creature), "8 counters");
            assert!(!kw(t, s, K::Flying) && !kw(t, s, K::Vigilance));
            station(t, goblin);
            assert_eq!(t.counters(s, "charge"), 9);
            assert!(is_a(t, s, CardType::Creature) && is_a(t, s, CardType::Artifact));
            assert_eq!(pt(t, s), (4, 4));
            assert!(kw(t, s, K::Flying) && kw(t, s, K::Vigilance));
            declared(t, &[s, walker]);
            assert!(!tapped(t, s) && tapped(t, walker), "vigilance");
            assert!(!legal_blocks(t, P1, &[(ground, s)]), "flying");
            assert!(legal_blocks(t, P1, &[(ground, walker)]));
            assert!(legal_blocks(t, P1, &[(drake, s)]));
            finish_combat(t);
            assert_eq!(t.life(P1), 14);
            t.g.add_counters(obj(s), "charge", 1, None);
            assert!(is_a(t, s, CardType::Creature) && kw(t, s, K::Flying), "ten");
            t.g.remove_counters(obj(s), "charge", 2);
            assert!(!is_a(t, s, CardType::Creature) && !kw(t, s, K::Flying));
        }),
        // "As long as this creature is modified, it has '{T}: Add {G}{G}.'"
        ("Orochi Merge-Keeper", |t, n| {
            let text = "{g}{g}";
            let k = t.battlefield(P0, n);
            let other = t.battlefield(P0, "Hill Giant");
            t.g.add_counters(obj(other), "charge", 1, None);
            assert!(!has_act(t, k, text), "only another creature is modified");
            t.g.remove_counters(obj(other), "charge", 1);
            assert!(!has_act(t, k, text), "not modified");
            taps_for(t, P0, k, "{t}: add {g}", ManaType::G, 1);
            // With a counter of any kind, put there by anyone.
            t.g.untap(k);
            t.g.add_counters(obj(k), "charge", 1, None);
            assert!(!has_act(t, other, text), "\"it\"");
            taps_for(t, P0, k, text, ManaType::G, 2);
            assert!(tapped(t, k));
            assert!(act(t, P0, k, text, &[]).is_err(), "tapped");
            ruling!(
                "Orochi Merge-Keeper",
                "no matter what kind of counter it is or which player put it on that creature"
            );
            t.g.remove_counters(obj(k), "charge", 1);
            assert!(!has_act(t, k, text));
            // Enchanted by an Aura its controller controls.
            let aura = on(t, "Holy Strength", k);
            assert!(has_act(t, k, text));
            leaves(t, aura);
            ruling!(
                "Orochi Merge-Keeper",
                "An Aura controlled by an opponent does not cause a creature you control to be modified."
            );
            let aura = t.battlefield(P1, "Holy Strength");
            assert!(t.g.attach(aura, obj(k)));
            assert_eq!(pt(t, k), (2, 3));
            assert!(!has_act(t, k, text), "P1's Aura");
            leaves(t, aura);
            ruling!(
                "Orochi Merge-Keeper",
                "A creature that is equipped is considered modified no matter who controls the Equipment that's attached to it."
            );
            let sword = t.battlefield(P1, "Bonesplitter");
            assert!(!has_act(t, k, text));
            assert!(t.g.attach(sword, obj(k)));
            assert!(has_act(t, k, text), "P1's Equipment");
            // In P1's turn, too.
            t.set_step(P1, Step::Upkeep);
            t.g.untap(k);
            taps_for(t, P0, k, text, ManaType::G, 2);
        }),
        // "{6}{U}: Monstrosity 4. As long as this creature is monstrous, it has hexproof."
        ("Skittering Crustacean", |t, n| {
            let c = t.battlefield(P0, n);
            let grown = with_p1p1(t, P0, n, 4);
            targetable(t, P1, &[c, grown], &[]);
            t.lands(P0, "Island", 7);
            t.activate(P0, c, 0, &[]).unwrap();
            t.resolve_all();
            assert_eq!(pt(t, c), (6, 7));
            targetable(t, P1, &[grown], &[c]);
            targetable(t, P0, &[grown, c], &[]);
            assert!(!kw(t, grown, K::Hexproof), "+1/+1 counters aren't enough");
            // It stays monstrous without its counters.
            t.g.remove_counters(obj(c), "+1/+1", 4);
            assert_eq!(pt(t, c), (2, 3));
            targetable(t, P1, &[], &[c]);
        }),
        // "{4}{G}{G}: Monstrosity 2. As long as this creature is monstrous, it has reach."
        ("Swarmborn Giant", |t, n| {
            let g = t.battlefield(P0, n);
            let other = t.battlefield(P0, n);
            t.lands(P0, "Forest", 12);
            let flyer = t.battlefield(P1, "Air Elemental");
            t.activate(P0, g, 0, &[]).unwrap();
            t.resolve_all();
            assert_eq!(pt(t, g), (8, 8));
            ruling!("Swarmborn Giant", "Once a creature becomes monstrous, it can't become monstrous again. If the creature is already monstrous when the monstrosity ability resolves, nothing happens.");
            t.activate(P0, g, 0, &[]).unwrap();
            t.resolve_all();
            assert_eq!(pt(t, g), (8, 8));
            assert!(kw(t, g, K::Reach) && !kw(t, other, K::Reach));
            t.advance_to(P1, Step::Upkeep);
            declare(t, &[(flyer, pl(P0))]);
            t.advance_to(P1, Step::DeclareAttackers);
            assert!(!legal_blocks(t, P0, &[(other, flyer)]), "no reach");
            assert!(legal_blocks(t, P0, &[(g, flyer)]));
            block(t, P0, &[(g, flyer)]);
            finish_combat(t);
            assert!(!t.on_battlefield(flyer), "8 damage to a 4/4");
            assert_eq!((damage(t, g), t.life(P0)), (4, 20));
        }),
        // "Renown 1. As long as this creature is renowned, it has vigilance and '{T}: Add one
        // mana of any color.'"
        ("Honored Hierarch", |t, n| {
            let h = t.battlefield(P0, n);
            let grown = with_p1p1(t, P0, n, 1);
            assert!(!has_act(t, h, "any color") && !kw(t, h, K::Vigilance));
            declared(t, &[h]);
            assert!(tapped(t, h), "no vigilance yet");
            finish_combat(t);
            assert_eq!((t.life(P1), pt(t, h)), (19, (2, 2)), "renowned");
            assert!(has_act(t, h, "any color") && kw(t, h, K::Vigilance));
            assert!(!has_act(t, grown, "any color"), "only a counter");
            assert!(!kw(t, grown, K::Vigilance));
            p0_next_turn(t);
            declared(t, &[h, grown]);
            assert!(!tapped(t, h) && tapped(t, grown), "vigilance");
            pick_color(t, P0, ManaType::U);
            taps_for(t, P0, h, "any color", ManaType::U, 1);
            assert!(tapped(t, h));
            t.g.untap(h);
            pick_color(t, P0, ManaType::W);
            taps_for(t, P0, h, "any color", ManaType::W, 1);
        }),
    ]);
}

// ---------------------------------------------------------------------------
// Soulbond
// ---------------------------------------------------------------------------

/// P0's `name`, paired with a Grizzly Bears as that Bears enters, in P0's next turn, with an
/// unpaired Bears of P0's: (soulbond creature, partner, unpaired one). Checks that the pair
/// alone has `has`, and neither had it before it was paired.
fn pair(
    t: &mut TestGame,
    name: &str,
    has: fn(&mut TestGame, ObjectId) -> bool,
) -> (ObjectId, ObjectId, ObjectId) {
    let s = t.battlefield(P0, name);
    let theirs = t.battlefield(P1, "Grizzly Bears");
    assert!(!has(t, s), "unpaired");
    let b = t.enter(P0, "Grizzly Bears");
    t.settle();
    assert_eq!(waiting(t), 1, "soulbond triggers");
    t.answer_yes(P0, false);
    t.answer_choose(P0, &[]);
    t.resolve_all();
    t.clear_answers();
    assert!(!has(t, s) && !has(t, b), "P0 chose not to pair them");
    let partner = t.enter(P0, "Grizzly Bears");
    t.answer_yes(P0, true);
    t.answer_choose(P0, &[obj(partner)]);
    t.resolve_all();
    t.clear_answers();
    assert!(has(t, s) && has(t, partner), "both creatures of the pair");
    assert!(!has(t, b), "not an unpaired creature");
    assert!(!has(t, theirs));
    leaves(t, theirs);
    p0_next_turn(t);
    assert!(has(t, s) && has(t, partner), "as long as they're paired");
    (s, partner, b)
}

/// The pair is broken as `gone` leaves: `left` no longer has the ability.
fn unpaired(
    t: &mut TestGame,
    gone: ObjectId,
    left: ObjectId,
    has: fn(&mut TestGame, ObjectId) -> bool,
) {
    assert!(has(t, left) && t.on_battlefield(gone));
    kill(t, gone);
    assert!(!t.on_battlefield(gone) && t.on_battlefield(left));
    assert!(!has(t, left), "no longer paired");
}

#[test]
fn static_keywords_soulbond_pairs() {
    cr!(
        "702.95a", "702.95b", "702.95e", "611.3a", "702.2b", "702.7b", "702.9b", "702.11b",
        "702.15b", "702.17b", "702.19b", "702.20b"
    );
    cases(&[
        // "As long as this creature is paired with another creature, both creatures have
        // deathtouch."
        ("Nightshade Peddler", |t, n| {
            let has = |t: &mut TestGame, id| kw(t, id, K::Deathtouch);
            let (s, p, other) = pair(t, n, has);
            let w: Vec<_> = (0..3).map(|_| t.battlefield(P1, "Craw Wurm")).collect();
            to_blocks(t, &[s, p, other], &[(w[0], s), (w[1], p), (w[2], other)]);
            // Combat damage is dealt simultaneously: the pair's Wurms die.
            finish_combat(t);
            assert!(!t.on_battlefield(w[0]) && !t.on_battlefield(w[1]));
            assert!(t.on_battlefield(w[2]), "2 damage from an unpaired Bears");
            assert_eq!(damage(t, w[2]), 2);
            let (s, p, _) = pair(t, n, has);
            unpaired(t, s, p, has);
        }),
        // "... both creatures have first strike."
        ("Hanweir Lancer", |t, n| {
            let has = |t: &mut TestGame, id| kw(t, id, K::FirstStrike);
            let (s, p, other) = pair(t, n, has);
            let b: Vec<_> = (0..3).map(|_| t.battlefield(P1, "Grizzly Bears")).collect();
            to_blocks(t, &[s, p, other], &[(b[0], s), (b[1], p), (b[2], other)]);
            finish_combat(t);
            assert!(b.iter().all(|x| !t.on_battlefield(*x)));
            assert!(t.on_battlefield(s) && t.on_battlefield(p), "struck first");
            assert_eq!((damage(t, s), damage(t, p)), (0, 0));
            assert!(!t.on_battlefield(other), "an unpaired Bears trades");
            unpaired(t, p, s, has);
        }),
        // "... both creatures have flying."
        ("Wingcrafter", |t, n| {
            let has = |t: &mut TestGame, id| kw(t, id, K::Flying);
            let (s, p, other) = pair(t, n, has);
            let ground = t.battlefield(P1, "Hill Giant");
            let drake = t.battlefield(P1, "Wind Drake");
            declared(t, &[s, p, other]);
            for a in [s, p] {
                assert!(!legal_blocks(t, P1, &[(ground, a)]), "flying");
                assert!(legal_blocks(t, P1, &[(drake, a)]));
            }
            block(t, P1, &[(ground, other)]);
            finish_combat(t);
            assert_eq!(t.life(P1), 20 - 1 - 2);
            assert!(!t.on_battlefield(other), "blocked by the Giant");
            unpaired(t, s, p, has);
        }),
        // "... both creatures have hexproof."
        ("Elgaud Shieldmate", |t, n| {
            let has = |t: &mut TestGame, id| kw(t, id, K::Hexproof);
            let (s, p, other) = pair(t, n, has);
            targetable(t, P1, &[other], &[s, p]);
            targetable(t, P0, &[s, p, other], &[]);
            unpaired(t, p, s, has);
            targetable(t, P1, &[s, other], &[]);
        }),
        // "... both creatures have lifelink."
        ("Nearheath Pilgrim", |t, n| {
            let has = |t: &mut TestGame, id| kw(t, id, K::Lifelink);
            let (s, p, other) = pair(t, n, has);
            attack_p1(t, &[s, other]);
            assert_eq!((t.life(P0), t.life(P1)), (22, 16), "2 of the 4 damage");
            p0_next_turn(t);
            attack_p1(t, &[p, other]);
            assert_eq!((t.life(P0), t.life(P1)), (24, 12), "the partner's 2");
            unpaired(t, s, p, has);
        }),
        // "... both creatures have reach."
        ("Geist Trappers", |t, n| {
            let has = |t: &mut TestGame, id| kw(t, id, K::Reach);
            let (s, p, other) = pair(t, n, has);
            t.advance_to(P1, Step::Upkeep);
            let hawk = t.battlefield(P1, "Suntail Hawk");
            let drake = t.battlefield(P1, "Wind Drake");
            declare(t, &[(hawk, pl(P0)), (drake, pl(P0))]);
            t.advance_to(P1, Step::DeclareAttackers);
            assert!(!legal_blocks(t, P0, &[(other, hawk)]), "no reach");
            block(t, P0, &[(s, drake), (p, hawk)]);
            finish_combat(t);
            assert!(!t.on_battlefield(hawk) && !t.on_battlefield(drake));
            assert_eq!((t.life(P0), damage(t, s), damage(t, p)), (20, 2, 1));
            unpaired(t, p, s, has);
        }),
        // "... both creatures have trample."
        ("Pathbreaker Wurm", |t, n| {
            let has = |t: &mut TestGame, id| kw(t, id, K::Trample);
            let (s, p, other) = pair(t, n, has);
            let b: Vec<_> = (0..3)
                .map(|_| t.battlefield(P1, "Fugitive Wizard"))
                .collect();
            to_blocks(t, &[s, p, other], &[(b[0], s), (b[1], p), (b[2], other)]);
            finish_combat(t);
            // 6 - 1 and 2 - 1 trample over; the unpaired Bears' damage doesn't.
            assert_eq!(t.life(P1), 20 - 5 - 1);
            assert!(b.iter().all(|x| !t.on_battlefield(*x)));
            unpaired(t, s, p, has);
        }),
        // "... both creatures have vigilance."
        ("Spectral Gateguards", |t, n| {
            let has = |t: &mut TestGame, id| kw(t, id, K::Vigilance);
            let (s, p, other) = pair(t, n, has);
            declared(t, &[s, p, other]);
            assert!(!tapped(t, s) && !tapped(t, p) && tapped(t, other));
            finish_combat(t);
            assert_eq!(t.life(P1), 14, "they did attack");
            unpaired(t, p, s, has);
        }),
        // "As long as this creature is paired with another creature, each of those creatures
        // has '{2}{U}: Untap this creature.'"
        ("Galvanic Alchemist", |t, n| {
            let has = |t: &mut TestGame, id| has_act(t, id, "untap ~");
            let (s, p, other) = pair(t, n, has);
            for x in [s, p, other] {
                t.g.tap(x);
            }
            t.lands(P0, "Island", 2);
            let untap = "untap ~";
            assert!(act(t, P0, p, untap, &[]).is_err(), "{{2}}{{U}}");
            t.lands(P0, "Island", 1);
            t.lands(P1, "Island", 3);
            assert!(act(t, P1, p, untap, &[]).is_err(), "P0's creature");
            act(t, P0, p, untap, &[]).unwrap();
            assert_eq!(untapped(t, P0, "Island"), 0, "paid");
            t.resolve_all();
            assert!(!tapped(t, p), "the creature with the ability");
            assert!(tapped(t, s) && tapped(t, other), "and no other");
            t.lands(P0, "Island", 3);
            act(t, P0, s, untap, &[]).unwrap();
            t.resolve_all();
            assert!(!tapped(t, s) && tapped(t, other));
            unpaired(t, s, p, has);
        }),
    ]);
}
