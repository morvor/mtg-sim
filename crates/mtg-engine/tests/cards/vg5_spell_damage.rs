//! Structure-coverage tests (item `verified-gap-5`): instants and sorceries that deal a
//! fixed amount of damage, with a condition ("if you attacked this turn", "if this spell
//! was kicked", threshold, void, teamwork) or a rider (tap, the Ring tempts you, incubate,
//! scry, discard, roll a d20). Each case casts its card and checks the exact damage, that
//! nothing else is damaged, the offered targets, the rider, and both sides of the
//! condition. The helpers at the top are shared by the `vg5_spell_damage_*` files.

use super::vg5_common::*;
pub use super::vg5_damage_common::target_range;
use mtg_engine::card::card;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind as K;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{CardType, Supertype};
use mtg_engine::*;

/// What `e` has been dealt: the life a player has lost from 20, the damage marked on a
/// creature, or the loyalty a planeswalker has lost from its printed loyalty.
pub fn hurt(t: &TestGame, e: Entity) -> i32 {
    match e {
        Entity::Player(p) => 20 - t.life(p),
        Entity::Object(id) if t.obj_now(id).chars.is(CardType::Planeswalker) => {
            let printed = card(&t.obj_now(id).chars.name).front().chars.loyalty;
            printed.expect("printed loyalty") as i32 - t.counters(id, "loyalty") as i32
        }
        Entity::Object(id) => {
            assert!(t.on_battlefield(id), "{id:?} is still on the battlefield");
            damage(t, id)
        }
    }
}

/// `hurt` for each of `es`.
pub fn hurts(t: &TestGame, es: &[Entity]) -> Vec<i32> {
    es.iter().map(|e| hurt(t, *e)).collect()
}

/// P1's Ancient Brontodon (9/9), planeswalker (Karn Liberated, loyalty 6) and noncreature
/// artifact (Sol Ring): one of each kind of target.
pub fn dummies(t: &mut TestGame) -> (ObjectId, ObjectId, ObjectId) {
    (
        t.battlefield(P1, "Ancient Brontodon"),
        t.battlefield(P1, "Karn Liberated"),
        t.battlefield(P1, "Sol Ring"),
    )
}

/// Asserts that P0's most recent target choice was of "any target" (CR 115.4): both
/// players, the creature and the planeswalker, not the artifact.
pub fn offers_any(t: &TestGame, d: (ObjectId, ObjectId, ObjectId)) {
    offers(t, &[pl(P0), pl(P1), obj(d.0), obj(d.1)], &[obj(d.2)]);
}

/// The candidates of P0's `i`th target choice counted from the last (0: the last one).
pub fn slot_from_end(t: &TestGame, i: usize) -> Vec<Entity> {
    target_choices(t, P0)
        .into_iter()
        .rev()
        .nth(i)
        .expect("a target choice")
}

/// Asserts that a set of candidates has every one of `yes` and none of `no`.
pub fn has(o: &[Entity], yes: &[Entity], no: &[Entity]) {
    for e in yes {
        assert!(o.contains(e), "{e:?} is offered");
    }
    for e in no {
        assert!(!o.contains(e), "{e:?} isn't offered");
    }
}

/// The fewest and the most objects the most recent choice of objects could take.
pub fn last_range(t: &TestGame) -> (u32, u32) {
    t.asked()
        .into_iter()
        .rev()
        .find_map(|(_, d)| match d {
            Decision::ChooseEntities { min, max, .. } => Some((min, max)),
            _ => None,
        })
        .expect("no choice was asked")
}

/// The untapped lands `p` controls.
pub fn open_lands(t: &TestGame, p: PlayerId) -> usize {
    t.g.battlefield
        .iter()
        .filter(|id| {
            let o = t.obj_now(**id);
            o.controller == p && o.chars.is_land() && !o.tapped
        })
        .count()
}

/// Moves on to P0's next precombat main phase.
pub fn p0_next_main(t: &mut TestGame) {
    next_turn(t);
    t.advance_to(P0, Step::PrecombatMain);
    t.resolve_all();
}

/// P0 attacks P1 with a Grizzly Bears of its own this turn (2 damage), then P0's postcombat
/// main phase begins; returns the attacker.
pub fn raid(t: &mut TestGame) -> ObjectId {
    let b = t.battlefield(P0, "Grizzly Bears");
    attack_p1(t, &[b]);
    assert_eq!(hurt(t, pl(P1)), 2, "the attack happened");
    t.advance_to(P0, Step::PostcombatMain);
    b
}

/// It becomes P1's turn; P1 attacks P0 with a Grizzly Bears (2 damage), and P1's postcombat
/// main phase begins. P0 may cast spells as though they had flash (Vedalken Orrery).
pub fn p1_raids(t: &mut TestGame) {
    t.battlefield(P0, "Vedalken Orrery");
    let b = t.battlefield(P1, "Grizzly Bears");
    next_turn(t);
    declare(t, &[(b, pl(P0))]);
    t.advance_to(P1, Step::PostcombatMain);
    assert_eq!(hurt(t, pl(P0)), 2, "P1's attack happened");
}

/// Puts `n` cards into `p`'s graveyard.
pub fn fill_graveyard(t: &mut TestGame, p: PlayerId, n: usize) {
    for _ in 0..n {
        t.graveyard(p, "Grizzly Bears");
    }
}

/// Whether P0 has been asked a yes/no question.
pub fn asked_yes_no(t: &TestGame) -> bool {
    t.asked()
        .iter()
        .any(|(p, d)| *p == P0 && matches!(d, Decision::YesNo { .. }))
}

/// `p` regenerates `id` (casting Regenerate): it has a regeneration shield.
pub fn shield(t: &mut TestGame, p: PlayerId, id: ObjectId) {
    cast_resolve(t, p, "Regenerate", &[obj(id)]);
}

/// P0 casts `name` at the entities `targets` (one per slot) paid with the lands `pay` adds
/// and `extra` Wastes, paying its kicker (or another optional cost), and resolves the stack.
pub fn cast_kicked(t: &mut TestGame, name: &str, extra: usize, targets: &[Entity]) {
    let c = pay(t, P0, name);
    t.lands(P0, "Wastes", extra);
    for e in targets {
        t.answer_targets(P0, &[*e]);
    }
    t.cast(P0, c).kicked(true).go();
    t.resolve_all();
}

#[test]
fn turret_pays_three_energy() {
    cr!("107.14", "602.2b", "601.2h", "120.3a", "120.3c");
    cases(&[
        // "{T}, Pay {E}{E}{E}: This artifact deals 2 damage to target player or
        // planeswalker."
        ("Consulate Turret", |t, n| {
            ruling!(
                "Consulate Turret",
                "You can't pay more energy counters than you have."
            );
            let (w, pw, rock) = dummies(t);
            let s = t.battlefield(P0, n);
            let energy = |t: &TestGame, p: PlayerId| {
                t.g.player(p).counters.get("energy").copied().unwrap_or(0)
            };
            let give = |t: &mut TestGame, p: PlayerId, k: u32| {
                t.g.add_counters(pl(p), "energy", k, None);
            };
            give(t, P0, 2);
            give(t, P1, 5);
            let shoot = |t: &mut TestGame, e: Entity| {
                super::structure_activated_2::act(t, P0, s, "2 damage", &[e]).is_ok()
            };
            assert!(!shoot(t, pl(P1)), "two energy isn't enough");
            t.clear_answers();
            give(t, P0, 5);
            t.g.tap(s);
            assert!(!shoot(t, pl(P1)), "tapped");
            t.clear_answers();
            t.g.untap(s);
            assert!(shoot(t, pl(P1)));
            offers(t, &[pl(P0), pl(P1), obj(pw)], &[obj(w), obj(rock)]);
            assert!(tapped(t, s), "{{T}}");
            assert_eq!((energy(t, P0), energy(t, P1)), (4, 5), "three paid");
            assert_eq!(hurt(t, pl(P1)), 0, "not before it resolves");
            t.resolve_all();
            assert_eq!(
                hurts(t, &[pl(P1), pl(P0), obj(w), obj(pw)]),
                vec![2, 0, 0, 0]
            );
            t.g.untap(s);
            assert!(shoot(t, obj(pw)));
            t.resolve_all();
            assert_eq!(energy(t, P0), 1);
            assert_eq!(hurts(t, &[pl(P1), obj(pw)]), vec![2, 2], "a planeswalker");
        }),
    ]);
}

#[test]
fn spree_outlaws() {
    cr!("702.172a", "700.2d", "601.2h", "120.3e");
    cases(&[
        // "Spree. + {1} — ~ deals 2 damage to each outlaw creature. + {1} — ~ deals 2 damage
        // to each non-outlaw creature."
        ("Caught in the Crossfire", |t, n| {
            ruling!(
                "Caught in the Crossfire",
                "as long as it has at least one, it’s an outlaw"
            );
            ruling!(
                "Caught in the Crossfire",
                "You must choose at least one of the listed modes and pay its associated additional cost"
            );
            // An Assassin, a Mercenary, a Pirate, a Rogue and a Warlock are outlaws (one of
            // P0's); a Goblin Warrior and a Human Soldier aren't.
            let setup = |t: &mut TestGame| {
                let out = [
                    t.battlefield(P1, "Ramses Overdark"),
                    t.battlefield(P1, "Robaran Mercenaries"),
                    t.battlefield(P1, "Ramirez DePietro"),
                    t.battlefield(P0, "Bane Alley Blackguard"),
                    t.battlefield(P1, "Scathing Shadelock // Venomous Words"),
                ];
                let not = [
                    t.battlefield(P1, "Craw Wurm"),
                    t.battlefield(P0, "Border Guard"),
                ];
                (out, not, t.battlefield(P1, "Karn Liberated"))
            };
            let check = |t: &TestGame, o: &[ObjectId], n: &[ObjectId], a: i32, b: i32| {
                for id in o {
                    let name = &t.obj_now(*id).chars.name;
                    assert_eq!(damage(t, *id), a, "outlaw {name}");
                }
                for id in n {
                    let name = &t.obj_now(*id).chars.name;
                    assert_eq!(damage(t, *id), b, "non-outlaw {name}");
                }
                assert_eq!((t.life(P0), t.life(P1)), (20, 20), "creatures only");
            };
            for (modes, extra, a, b) in [
                (&[0usize][..], 1, 2, 0),
                (&[1][..], 1, 0, 2),
                (&[0, 1][..], 2, 2, 2),
            ] {
                *t = TestGame::new(2);
                let (o, not, pw) = setup(t);
                let c = pay(t, P0, n);
                t.lands(P0, "Wastes", extra - 1);
                assert!(
                    t.cast(P0, c).modes(modes).try_go().is_err(),
                    "one {{1}} short for the modes {modes:?}"
                );
                t.clear_answers();
                t.battlefield(P0, "Wastes");
                t.cast(P0, c).modes(modes).go();
                assert_eq!(open_lands(t, P0), 0, "{{1}} for each mode");
                let choice = t.asked().into_iter().rev().find_map(|(_, d)| match d {
                    Decision::ChooseModes {
                        min,
                        max,
                        allow_repeat,
                        ..
                    } => Some((min, max, allow_repeat)),
                    _ => None,
                });
                assert_eq!(choice, Some((1, 2, false)), "one or both, each once");
                t.resolve_all();
                check(t, &o, &not, a, b);
                assert_eq!(hurt(t, obj(pw)), 0);
            }
            // Without {1} for a mode it can't be cast at all.
            *t = TestGame::new(2);
            setup(t);
            let c = pay(t, P0, n);
            assert!(t.cast(P0, c).modes(&[]).try_go().is_err(), "no mode");
            assert_eq!(open_lands(t, P0), 2, "nothing was paid");
        }),
    ]);
}

#[test]
fn damage_to_any_target() {
    cr!("115.4", "608.2c", "120.3a", "120.3c", "120.3e");
    cases(&[
        // "Plasma Bolt deals 2 damage to any target. Void — Plasma Bolt deals 3 damage
        // instead if a nonland permanent left the battlefield this turn or a spell was
        // warped this turn."
        ("Plasma Bolt", |t, n| {
            let d = dummies(t);
            let f = t.battlefield(P1, "Forest");
            cast_resolve(t, P0, n, &[pl(P1)]);
            offers_any(t, d);
            assert_eq!(hurts(t, &[pl(P1), obj(d.0), obj(d.1)]), vec![2, 0, 0]);
            // A land leaving doesn't count; a nonland permanent does.
            kill(t, f);
            cast_resolve(t, P0, n, &[obj(d.0)]);
            assert_eq!(hurt(t, obj(d.0)), 2, "only a land left");
            kill(t, d.2);
            cast_resolve(t, P0, n, &[obj(d.0)]);
            assert_eq!(hurt(t, obj(d.0)), 2 + 3, "a nonland permanent left");
            // Only this turn.
            p0_next_main(t);
            cast_resolve(t, P0, n, &[obj(d.1)]);
            assert_eq!(hurt(t, obj(d.1)), 2, "it left in an earlier turn");
            // A spell warped this turn (nothing has left the battlefield).
            *t = TestGame::new(2);
            t.lands(P0, "Wastes", 3);
            let c = t.hand(P0, "Bygone Colossus");
            t.cast(P0, c).method(CastMethod::Keyword(K::Warp)).go();
            t.resolve_all();
            assert_eq!(count_named(t, P0, "Bygone Colossus"), 1);
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(hurt(t, pl(P1)), 3, "a spell was warped");
            // The same card cast for its mana cost isn't warped.
            *t = TestGame::new(2);
            let c = pay(t, P0, "Bygone Colossus");
            t.cast(P0, c).go();
            t.resolve_all();
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(hurt(t, pl(P1)), 2, "not warped");
        }),
        // "Searing Barb deals 2 damage to any target. If it's a creature, it can't block
        // this turn. Incubate 1."
        ("Searing Barb", |t, n| {
            cr!("701.53a", "514.2");
            let d = dummies(t);
            let other = t.battlefield(P1, "Craw Wurm");
            cast_resolve(t, P0, n, &[obj(d.0)]);
            offers_any(t, d);
            assert_eq!(
                hurts(t, &[obj(d.0), obj(other), obj(d.1), pl(P1)]),
                vec![2, 0, 0, 0]
            );
            let toks = all_tokens(t, P0);
            assert_eq!(toks.len(), 1);
            let tok = toks[0];
            assert!(t.obj_now(tok).chars.has_subtype("Incubator"));
            assert!(is_a(t, tok, CardType::Artifact) && !is_a(t, tok, CardType::Creature));
            assert_eq!(t.counters(tok, "+1/+1"), 1, "incubate 1");
            // "{2}: Transform this token." into a 0/0 Phyrexian artifact creature.
            t.battlefield(P0, "Wastes");
            assert!(super::structure_activated_2::act(t, P0, tok, "transform", &[]).is_err());
            t.battlefield(P0, "Wastes");
            super::structure_activated_2::act(t, P0, tok, "transform", &[]).expect("{2}");
            t.resolve_all();
            assert!(is_a(t, tok, CardType::Creature) && is_a(t, tok, CardType::Artifact));
            assert!(t.obj_now(tok).chars.has_subtype("Phyrexian"));
            assert_eq!(pt(t, tok), (1, 1), "0/0 with its counter");
            // The Brontodon can't block; the other creature could.
            let a = t.battlefield(P0, "Hill Giant");
            assert!(!t.g.can_block_at_all(d.0) && t.g.can_block_at_all(other));
            t.attack(&[(a, pl(P1))], &[(d.0, a)]);
            t.resolve_all();
            assert!(t.on_battlefield(a), "not blocked by the Brontodon");
            assert_eq!(hurt(t, pl(P1)), 3);
            next_turn(t);
            assert!(t.g.can_block_at_all(d.0), "only this turn");
            // A player: nothing is kept from blocking; it still incubates.
            *t = TestGame::new(2);
            let w = t.battlefield(P1, "Craw Wurm");
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(hurts(t, &[pl(P1), obj(w)]), vec![2, 0]);
            assert!(t.g.can_block_at_all(w));
            assert_eq!(tokens(t, P0, "Incubator").len(), 1);
            // A planeswalker that becomes a creature later in the turn can block: it was no
            // creature when it was dealt the damage.
            *t = TestGame::new(2);
            let d = dummies(t);
            cast_resolve(t, P0, n, &[obj(d.1)]);
            let gift = t.battlefield(P1, "Luxior, Giada's Gift");
            assert!(t.g.attach_as_creature(gift, obj(d.1)), "equip planeswalker");
            t.g.recompute();
            assert!(is_a(t, d.1, CardType::Creature) && t.g.can_block_at_all(d.1));
        }),
        // "As an additional cost to cast this spell, sacrifice a permanent. Foundry Helix
        // deals 4 damage to any target. If the sacrificed permanent was an artifact, you
        // gain 4 life."
        ("Foundry Helix", |t, n| {
            cr!("118.8", "601.2h", "608.2h");
            let d = dummies(t);
            let ring = t.battlefield(P0, "Sol Ring");
            let elf = t.battlefield(P0, "Llanowar Elves");
            t.answer_choose(P0, &[obj(ring)]);
            let c = pay(t, P0, n);
            t.cast(P0, c).target(obj(d.0)).go();
            offers_any(t, d);
            has(
                &last_offered(t),
                &[obj(ring), obj(elf)],
                &[obj(d.2), obj(d.0)],
            );
            assert!(t.in_graveyard(P0, "Sol Ring"), "sacrificed as a cost");
            t.resolve_all();
            assert_eq!(hurts(t, &[obj(d.0), obj(d.1), pl(P1)]), vec![4, 0, 0]);
            assert_eq!(t.life(P0), 24, "an artifact");
            t.answer_choose(P0, &[obj(elf)]);
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert!(t.in_graveyard(P0, "Llanowar Elves"));
            assert_eq!((t.life(P0), t.life(P1)), (24, 16), "not an artifact");
            // Without a permanent to sacrifice it can't be cast.
            *t = TestGame::new(2);
            t.battlefield(P1, "Sol Ring");
            for m in [ManaType::R, ManaType::W, ManaType::C] {
                t.g.players[0].mana_pool.add_type(m, 1);
            }
            let c = t.hand(P0, n);
            assert!(t.cast(P0, c).target(pl(P1)).try_go().is_err());
            t.clear_answers();
            t.battlefield(P0, "Forest");
            t.cast(P0, c).target(pl(P1)).go();
            t.resolve_all();
            assert_eq!((t.life(P0), t.life(P1)), (20, 16), "a land will do");
            assert!(t.in_graveyard(P0, "Forest"));
        }),
        // "Arrow Storm deals 4 damage to any target. Raid — If you attacked this turn,
        // instead Arrow Storm deals 5 damage to that permanent or player and the damage
        // can't be prevented."
        ("Arrow Storm", |t, n| {
            cr!("615.12");
            ruling!(
                "Arrow Storm",
                "That creature doesn't have to still be on the battlefield."
            );
            let d = dummies(t);
            cast_resolve(t, P0, n, &[obj(d.0)]);
            offers_any(t, d);
            assert_eq!(hurts(t, &[obj(d.0), obj(d.1), pl(P1)]), vec![4, 0, 0]);
            cast_resolve(t, P0, "Mending Hands", &[obj(d.0)]);
            cast_resolve(t, P0, n, &[obj(d.0)]);
            assert_eq!(hurt(t, obj(d.0)), 4, "without raid it can be prevented");
            // Raid (the attacker has since died).
            *t = TestGame::new(2);
            let d = dummies(t);
            let b = raid(t);
            kill(t, b);
            cast_resolve(t, P0, "Mending Hands", &[obj(d.0)]);
            cast_resolve(t, P0, n, &[obj(d.0)]);
            assert_eq!(hurt(t, obj(d.0)), 5, "5, unpreventable");
            // The shield is still there, for another source's damage.
            cast_resolve(t, P0, "Shock", &[obj(d.0)]);
            assert_eq!(hurt(t, obj(d.0)), 5, "only that damage");
            cast_resolve(t, P0, "Mending Hands", &[pl(P1)]);
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(hurt(t, pl(P1)), 2 + 5, "a player too");
            cast_resolve(t, P0, "Mending Hands", &[obj(d.1)]);
            cast_resolve(t, P0, n, &[obj(d.1)]);
            assert_eq!(hurt(t, obj(d.1)), 5, "and a planeswalker");
            // You attacked in an earlier turn.
            p0_next_main(t);
            cast_resolve(t, P0, n, &[obj(d.0)]);
            assert_eq!(hurt(t, obj(d.0)), 4, "an earlier turn's attack");
            // An opponent attacked this turn.
            *t = TestGame::new(2);
            let d = dummies(t);
            p1_raids(t);
            cast_resolve(t, P0, n, &[obj(d.0)]);
            assert_eq!(hurt(t, obj(d.0)), 4, "an opponent attacked");
        }),
        // "Vibrant Outburst deals 3 damage to any target. Tap up to one target creature."
        ("Vibrant Outburst", |t, n| {
            cr!("115.6", "701.26a");
            let d = dummies(t);
            let g = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Craw Wurm");
            cast_resolve(t, P0, n, &[pl(P1), obj(g)]);
            has(
                &slot_from_end(t, 1),
                &[pl(P0), pl(P1), obj(d.0), obj(d.1)],
                &[obj(d.2)],
            );
            has(
                &slot_from_end(t, 0),
                &[obj(g), obj(d.0), obj(mine)],
                &[pl(P0), pl(P1), obj(d.1), obj(d.2)],
            );
            assert_eq!(target_range(t), (0, 1), "up to one");
            assert_eq!(hurts(t, &[pl(P1), obj(g), obj(d.0)]), vec![3, 0, 0]);
            assert!(tapped(t, g) && !tapped(t, d.0) && !tapped(t, mine));
            // One creature may be both targets.
            cast_resolve(t, P0, n, &[obj(d.0), obj(d.0)]);
            assert_eq!(hurt(t, obj(d.0)), 3);
            assert!(tapped(t, d.0));
            // No second target.
            *t = TestGame::new(2);
            let d = dummies(t);
            let c = pay(t, P0, n);
            t.answer_targets(P0, &[obj(d.1)]);
            t.answer_targets(P0, &[]);
            t.cast(P0, c).go();
            t.resolve_all();
            assert_eq!(hurt(t, obj(d.1)), 3);
            assert!(!tapped(t, d.0), "up to one: none");
        }),
        // "Ranger's Firebrand deals 2 damage to any target. The Ring tempts you."
        ("Ranger's Firebrand", |t, n| {
            cr!("701.54a", "701.54c", "608.2b");
            ruling!(
                "Ranger's Firebrand",
                "The Ring can tempt you even if you don't control a creature."
            );
            ruling!("Ranger's Firebrand", "The Ring won't tempt you.");
            let d = dummies(t);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let giant = t.battlefield(P0, "Hill Giant");
            t.answer_choose(P0, &[obj(giant)]);
            cast_resolve(t, P0, n, &[obj(d.1)]);
            offers_any(t, d);
            assert_eq!(hurts(t, &[obj(d.1), obj(d.0), pl(P1)]), vec![2, 0, 0]);
            has(&last_offered(t), &[obj(bears), obj(giant)], &[obj(d.0)]);
            assert_eq!(t.g.player(P0).ring_level, 1);
            assert_eq!(t.g.player(P1).ring_level, 0, "you");
            assert_eq!(t.g.player(P0).ring_bearer, Some(giant));
            t.g.recompute();
            assert!(t
                .obj_now(giant)
                .chars
                .supertypes
                .contains(Supertype::Legendary));
            assert!(!t
                .obj_now(bears)
                .chars
                .supertypes
                .contains(Supertype::Legendary));
            // The target became illegal: the Ring doesn't tempt you.
            cast_losing_target(t, n, d.0);
            assert_eq!(t.g.player(P0).ring_level, 1);
            // No creature.
            *t = TestGame::new(2);
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(hurt(t, pl(P1)), 2);
            assert_eq!(t.g.player(P0).ring_level, 1);
            assert_eq!(t.g.player(P0).ring_bearer, None);
        }),
    ]);
}

#[test]
fn damage_to_each() {
    cr!("608.2c", "115.10", "120.3a", "120.3e");
    cases(&[
        // "Reckless Blaze deals 5 damage to each creature. Whenever a creature you control
        // dealt damage this way dies this turn, add {R}."
        ("Reckless Blaze", |t, n| {
            cr!("603.7a", "514.2");
            let reds = |t: &TestGame| t.g.player(P0).mana_pool.count(ManaType::R);
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            let big = t.battlefield(P0, "Ancient Brontodon");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ox = t.battlefield(P1, "Looming Altisaur");
            let pw = t.battlefield(P1, "Karn Liberated");
            cast_resolve(t, P0, n, &[]);
            assert!(!t.on_battlefield(a) && !t.on_battlefield(b) && !t.on_battlefield(theirs));
            assert_eq!(
                hurts(t, &[obj(big), obj(ox), obj(pw), pl(P0), pl(P1)]),
                vec![5, 5, 0, 0, 0]
            );
            assert_eq!(reds(t), 2, "{{R}} for each of yours that died");
            kill(t, ox);
            assert_eq!(reds(t), 2, "an opponent's creature");
            let late = t.battlefield(P0, "Llanowar Elves");
            kill(t, late);
            assert_eq!(reds(t), 2, "not dealt damage this way");
            kill(t, big);
            assert_eq!(reds(t), 3, "it died later this turn");
            assert_eq!(t.g.player(P1).mana_pool.total(), 0);
            // Not in a later turn.
            *t = TestGame::new(2);
            let big = t.battlefield(P0, "Ancient Brontodon");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(damage(t, big), 5);
            next_turn(t);
            kill(t, big);
            assert!(!t.on_battlefield(big));
            assert_eq!(reds(t), 0, "only this turn");
        }),
        // "Kicker {2}. Canopy Surge deals 1 damage to each creature with flying and each
        // player. If this spell was kicked, it deals 4 damage to each creature with flying
        // and each player instead."
        ("Canopy Surge", |t, n| {
            cr!("702.33a", "702.33d");
            ruling!(
                "Canopy Surge",
                "If a spell's kicker cost was paid, the spell is \"kicked.\""
            );
            let setup = |t: &mut TestGame| {
                [
                    obj(t.battlefield(P1, "Goliath Sphinx")),
                    obj(t.battlefield(P0, "Sky Ruin Drake")),
                    obj(t.battlefield(P1, "Craw Wurm")),
                    obj(t.battlefield(P1, "Karn Liberated")),
                    pl(P0),
                    pl(P1),
                ]
            };
            let es = setup(t);
            t.lands(P0, "Wastes", 2);
            let c = pay(t, P0, n);
            t.cast(P0, c).kicked(false).go();
            assert_eq!(open_lands(t, P0), 2, "not kicked: {{2}} unspent");
            t.resolve_all();
            assert_eq!(hurts(t, &es), vec![1, 1, 0, 0, 1, 1]);
            *t = TestGame::new(2);
            let es = setup(t);
            cast_kicked(t, n, 2, &[]);
            assert_eq!(open_lands(t, P0), 0, "kicked: {{2}} more");
            assert_eq!(hurts(t, &es), vec![4, 4, 0, 0, 4, 4]);
            // One land too few to kick it: the casting is reversed, and it can be cast
            // without the kicker.
            *t = TestGame::new(2);
            let es = setup(t);
            let c = pay(t, P0, n);
            t.battlefield(P0, "Wastes");
            assert!(t.cast(P0, c).kicked(true).try_go().is_err(), "{{2}} more");
            t.clear_answers();
            assert_eq!(open_lands(t, P0), 3, "nothing was paid");
            t.cast(P0, c).kicked(false).go();
            t.resolve_all();
            assert_eq!(hurts(t, &es), vec![1, 1, 0, 0, 1, 1], "not kicked");
        }),
        // "Shadowstorm deals 2 damage to each creature with shadow."
        ("Shadowstorm", |t, n| {
            let theirs = t.battlefield(P1, "Stronghold Overseer");
            let mine = t.battlefield(P0, "Augur il-Vec");
            let small = t.battlefield(P1, "Thalakos Sentry");
            let flier = t.battlefield(P1, "Sky Ruin Drake");
            let w = t.battlefield(P0, "Craw Wurm");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(
                hurts(
                    t,
                    &[obj(theirs), obj(mine), obj(flier), obj(w), pl(P0), pl(P1)]
                ),
                vec![2, 2, 0, 0, 0, 0]
            );
            assert!(!t.on_battlefield(small), "toughness 2");
        }),
        // "Flamebreak deals 3 damage to each creature without flying and each player.
        // Creatures dealt damage this way can't be regenerated this turn."
        ("Flamebreak", |t, n| {
            cr!("701.19a", "701.19c", "514.2");
            let g = t.battlefield(P1, "Hill Giant");
            let w = t.battlefield(P1, "Craw Wurm");
            let mine = t.battlefield(P0, "Craw Wurm");
            let f = t.battlefield(P1, "Sky Ruin Drake");
            let pw = t.battlefield(P1, "Karn Liberated");
            for id in [g, w, f] {
                shield(t, P1, id);
            }
            cast_resolve(t, P0, n, &[]);
            assert!(!t.on_battlefield(g), "can't be regenerated");
            assert_eq!(
                hurts(t, &[obj(w), obj(mine), obj(f), obj(pw), pl(P0), pl(P1)]),
                vec![3, 3, 0, 0, 3, 3]
            );
            kill(t, w);
            assert!(!t.on_battlefield(w), "nor later this turn");
            kill(t, f);
            assert!(t.on_battlefield(f), "not dealt damage: it regenerates");
            assert!(tapped(t, f));
            next_turn(t);
            shield(t, P1, mine);
            kill(t, mine);
            assert!(t.on_battlefield(mine), "only this turn");
        }),
    ]);
}

#[test]
fn damage_to_a_creature_with_a_condition() {
    cr!("608.2c", "115.1a", "120.3e");
    cases(&[
        // "Teamwork 2. Helicarrier Strike deals 2 damage to target attacking or blocking
        // creature. If this spell was cast using teamwork, it deals 4 damage to that
        // creature instead."
        ("Helicarrier Strike", |t, n| {
            cr!("702.194a", "702.194b");
            let setup = |t: &mut TestGame| {
                let a = t.battlefield(P0, "Craw Wurm");
                let bl = t.battlefield(P1, "Ancient Brontodon");
                let home = t.battlefield(P1, "Looming Altisaur");
                let bears = t.battlefield(P0, "Grizzly Bears");
                declare(t, &[(a, pl(P1))]);
                block(t, P1, &[(bl, a)]);
                t.advance_to(P0, Step::DeclareBlockers);
                (a, bl, home, bears)
            };
            let (a, bl, home, bears) = setup(t);
            let c = pay(t, P0, n);
            t.cast(P0, c).kicked(false).target(obj(bl)).go();
            offers(t, &[obj(a), obj(bl)], &[obj(home), obj(bears), pl(P1)]);
            assert!(!tapped(t, bears));
            t.resolve_all();
            assert_eq!(hurts(t, &[obj(bl), obj(a), obj(home)]), vec![2, 0, 0]);
            // Cast using teamwork.
            *t = TestGame::new(2);
            let (a, bl, home, bears) = setup(t);
            let c = pay(t, P0, n);
            t.cast(P0, c).kicked(true).target(obj(bl)).go();
            assert!(tapped(t, bears), "total power 2 tapped");
            t.resolve_all();
            assert_eq!(hurts(t, &[obj(bl), obj(a), obj(home)]), vec![4, 0, 0]);
            // Total power 1 among untapped creatures: no teamwork; on an attacker.
            *t = TestGame::new(2);
            let (a, _, _, bears) = setup(t);
            t.g.tap(bears);
            let elf = t.battlefield(P0, "Llanowar Elves");
            let c = pay(t, P0, n);
            t.cast(P0, c).kicked(true).target(obj(a)).go();
            assert!(!tapped(t, elf));
            t.resolve_all();
            assert_eq!(hurt(t, obj(a)), 2, "not cast using teamwork");
        }),
        // "Firecannon Blast deals 3 damage to target creature. Raid — Firecannon Blast deals
        // 6 damage instead if you attacked this turn."
        ("Firecannon Blast", |t, n| {
            ruling!(
                "Firecannon Blast",
                "Raid abilities evaluate the entire turn to see if you attacked with a creature."
            );
            let d = dummies(t);
            cast_resolve(t, P0, n, &[obj(d.0)]);
            offers(t, &[obj(d.0)], &[pl(P1), obj(d.1), obj(d.2)]);
            assert_eq!(hurts(t, &[obj(d.0), pl(P1)]), vec![3, 0]);
            *t = TestGame::new(2);
            let d = dummies(t);
            let b = raid(t);
            kill(t, b);
            cast_resolve(t, P0, n, &[obj(d.0)]);
            assert_eq!(hurt(t, obj(d.0)), 6, "raid: 6 instead");
            p0_next_main(t);
            cast_resolve(t, P0, n, &[obj(d.0)]);
            assert_eq!(hurt(t, obj(d.0)), 3, "an earlier turn's attack");
            *t = TestGame::new(2);
            let d = dummies(t);
            p1_raids(t);
            cast_resolve(t, P0, n, &[obj(d.0)]);
            assert_eq!(hurt(t, obj(d.0)), 3, "an opponent attacked");
        }),
        // "Overwhelming Victory deals 5 damage to target creature. Each creature you control
        // gains trample and gets +X/+0 until end of turn, where X is the amount of excess
        // damage dealt this way."
        ("Overwhelming Victory", |t, n| {
            cr!("120.10", "514.2");
            ruling!(
                "Overwhelming Victory",
                "damage already marked on the creature is taken into account"
            );
            let g = t.battlefield(P1, "Hill Giant");
            let theirs = t.battlefield(P1, "Craw Wurm");
            let a = t.battlefield(P0, "Llanowar Elves");
            let b = t.battlefield(P0, "Craw Wurm");
            let rock = t.battlefield(P1, "Sol Ring");
            let copter = t.battlefield(P0, "Smuggler's Copter");
            t.g.deal_damage(theirs, obj(g), 1, false);
            t.settle();
            cast_resolve(t, P0, n, &[obj(g)]);
            offers(t, &[obj(g), obj(a)], &[pl(P1), obj(rock)]);
            assert!(!t.on_battlefield(g));
            assert_eq!(
                (pt(t, a), pt(t, b)),
                ((4, 1), (9, 4)),
                "2 was lethal: 3 excess"
            );
            works(t, a, &[K::Trample]);
            works(t, b, &[K::Trample]);
            assert_eq!(pt(t, theirs), (6, 4), "you control");
            assert!(!kw(t, theirs, K::Trample));
            assert!(!kw(t, copter, K::Trample), "not a creature");
            crewed_later(t, copter);
            let late = t.battlefield(P0, "Llanowar Elves");
            assert_eq!(pt(t, late), (1, 1), "came later");
            assert!(!kw(t, late, K::Trample));
            after_turn(t);
            assert_eq!((pt(t, a), pt(t, b)), ((1, 1), (6, 4)), "until end of turn");
            assert!(!kw(t, a, K::Trample));
            // No excess damage: trample and +0/+0. The damage is 5.
            *t = TestGame::new(2);
            let w = t.battlefield(P1, "Ancient Brontodon");
            let a = t.battlefield(P0, "Llanowar Elves");
            cast_resolve(t, P0, n, &[obj(w)]);
            assert_eq!(damage(t, w), 5);
            assert_eq!(pt(t, a), (1, 1));
            assert!(kw(t, a, K::Trample));
        }),
        // "Kamahl's Sledge deals 4 damage to target creature. Threshold — If there are seven
        // or more cards in your graveyard, instead Kamahl's Sledge deals 4 damage to that
        // creature and 4 damage to that creature's controller."
        ("Kamahl's Sledge", |t, n| {
            let d = dummies(t);
            fill_graveyard(t, P0, 6);
            fill_graveyard(t, P1, 8);
            cast_resolve(t, P0, n, &[obj(d.0)]);
            offers(t, &[obj(d.0)], &[pl(P1), obj(d.1), obj(d.2)]);
            assert_eq!(
                hurts(t, &[obj(d.0), pl(P0), pl(P1)]),
                vec![4, 0, 0],
                "six cards"
            );
            // The first Sledge is the seventh card.
            cast_resolve(t, P0, n, &[obj(d.0)]);
            assert_eq!(
                hurts(t, &[obj(d.0), pl(P0), pl(P1)]),
                vec![8, 0, 4],
                "threshold"
            );
            let mine = t.battlefield(P0, "Ancient Brontodon");
            cast_resolve(t, P0, n, &[obj(mine)]);
            assert_eq!(
                hurts(t, &[obj(mine), pl(P0), pl(P1)]),
                vec![4, 4, 4],
                "your own creature: you"
            );
        }),
        // "Misthios's Fury deals 3 damage to target creature. If you control an Equipment,
        // Misthios's Fury also deals 2 damage to that creature's controller."
        ("Misthios's Fury", |t, n| {
            let d = dummies(t);
            let e = t.battlefield(P1, "Bonesplitter");
            t.battlefield(P0, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(d.0)]);
            offers(t, &[obj(d.0)], &[pl(P1), obj(d.1), obj(d.2), obj(e)]);
            assert_eq!(
                hurts(t, &[obj(d.0), pl(P0), pl(P1)]),
                vec![3, 0, 0],
                "an opponent's Equipment"
            );
            t.battlefield(P0, "Bonesplitter");
            cast_resolve(t, P0, n, &[obj(d.0)]);
            assert_eq!(hurts(t, &[obj(d.0), pl(P0), pl(P1)]), vec![6, 0, 2]);
            let mine = t.battlefield(P0, "Craw Wurm");
            cast_resolve(t, P0, n, &[obj(mine)]);
            assert_eq!(
                hurts(t, &[obj(mine), pl(P0), pl(P1)]),
                vec![3, 2, 2],
                "that creature's controller"
            );
        }),
    ]);
}

#[test]
fn damage_to_a_creature_or_planeswalker() {
    cr!("608.2c", "115.1a", "120.3c", "120.3e");
    cases(&[
        // "Fated Conflagration deals 5 damage to target creature or planeswalker. If it's
        // your turn, scry 2."
        ("Fated Conflagration", |t, n| {
            cr!("701.22a", "608.2b");
            ruling!("Fated Conflagration", "You won’t scry.");
            let d = dummies(t);
            let forest = t.library_top(P0, "Forest");
            let island = t.library_top(P0, "Island");
            t.answer(
                P0,
                DecisionKind::Scry,
                Answer::Split(vec![forest], vec![island]),
            );
            cast_resolve(t, P0, n, &[obj(d.0)]);
            offers(t, &[obj(d.0), obj(d.1)], &[pl(P1), obj(d.2)]);
            assert_eq!(hurts(t, &[obj(d.0), obj(d.1), pl(P1)]), vec![5, 0, 0]);
            assert_eq!(scries(t), vec![2], "your turn");
            assert_eq!(top(t, P0), forest);
            assert_eq!(t.g.player(P0).library[0], island, "put on the bottom");
            cast_losing_target(t, n, d.0);
            assert_eq!(scries(t), vec![2], "no legal target: no scry");
            next_turn(t);
            cast_resolve(t, P0, n, &[obj(d.1)]);
            assert_eq!(hurt(t, obj(d.1)), 5, "a planeswalker");
            assert_eq!(scries(t), vec![2], "not your turn");
        }),
        // "Take Out the Trash deals 3 damage to target creature or planeswalker. If you
        // control a Raccoon, you may discard a card. If you do, draw a card."
        ("Take Out the Trash", |t, n| {
            cr!("608.2d", "701.9b");
            let d = dummies(t);
            t.battlefield(P1, "Bark-Knuckle Boxer");
            t.battlefield(P0, "Grizzly Bears");
            t.hand(P0, "Shock");
            cast_resolve(t, P0, n, &[obj(d.0)]);
            offers(t, &[obj(d.0), obj(d.1)], &[pl(P1), obj(d.2)]);
            assert_eq!(hurts(t, &[obj(d.0), obj(d.1), pl(P1)]), vec![3, 0, 0]);
            assert!(!asked_yes_no(t), "an opponent's Raccoon");
            assert!(t.in_hand(P0, "Shock"));
            // You control a Raccoon: discard and draw.
            t.battlefield(P0, "Bark-Knuckle Boxer");
            let keep = t.hand(P0, "Divination");
            let shock = t.g.find_in_zone(Zone::Hand(P0), "Shock")[0];
            let next = t.library_top(P0, "Island");
            t.answer_yes(P0, true);
            t.answer_choose(P0, &[obj(shock)]);
            cast_resolve(t, P0, n, &[obj(d.1)]);
            assert_eq!(hurt(t, obj(d.1)), 3);
            assert!(asked_yes_no(t));
            assert!(t.in_graveyard(P0, "Shock"));
            assert!(is_in(t, keep, Zone::Hand(P0)) && is_in(t, next, Zone::Hand(P0)));
            assert_eq!(t.hand_size(P0), 2);
            // Declined.
            t.answer_yes(P0, false);
            cast_resolve(t, P0, n, &[obj(d.0)]);
            assert_eq!(t.hand_size(P0), 2);
            assert!(is_in(t, keep, Zone::Hand(P0)) && is_in(t, next, Zone::Hand(P0)));
            // Nothing to discard: nothing drawn.
            *t = TestGame::new(2);
            let w = t.battlefield(P1, "Ancient Brontodon");
            t.battlefield(P0, "Bark-Knuckle Boxer");
            t.answer_yes(P0, true);
            cast_resolve(t, P0, n, &[obj(w)]);
            assert_eq!((damage(t, w), t.hand_size(P0)), (3, 0));
        }),
        // "Farideh's Fireball deals 5 damage to target creature or planeswalker. Roll a d20.
        // 1—9 | Farideh's Fireball deals 2 damage to each player. 10—20 | Farideh's Fireball
        // deals 2 damage to each opponent."
        ("Farideh's Fireball", |t, n| {
            cr!("706.2", "706.3a");
            for (roll, me) in [(1, 2), (9, 2), (10, 0), (20, 0)] {
                *t = TestGame::new(3);
                let d = dummies(t);
                t.g.dice.loaded.push_back(roll);
                cast_resolve(t, P0, n, &[obj(d.0)]);
                offers(t, &[obj(d.0), obj(d.1)], &[pl(P1), obj(d.2)]);
                assert!(t.g.dice.loaded.is_empty(), "rolled");
                assert_eq!(
                    hurts(t, &[obj(d.0), obj(d.1), pl(P0), pl(P1), pl(P2)]),
                    vec![5, 0, me, 2, 2],
                    "a {roll}"
                );
            }
        }),
        // "Chandra's Defeat deals 5 damage to target red creature or red planeswalker. If
        // that permanent is a Chandra planeswalker, you may discard a card. If you do, draw a
        // card."
        ("Chandra's Defeat", |t, n| {
            cr!("608.2d");
            let setup = |t: &mut TestGame| {
                (
                    t.battlefield(P1, "Chandra, Awakened Inferno"),
                    t.battlefield(P1, "Sarkhan the Mad"),
                    t.battlefield(P1, "Obsidian Giant"),
                    t.hand(P0, "Shock"),
                )
            };
            let (ch, sark, giant, shock) = setup(t);
            let white = t.battlefield(P1, "Looming Altisaur");
            let karn = t.battlefield(P1, "Karn Liberated");
            let ench = t.battlefield(P1, "Fervor");
            t.answer_yes(P0, true);
            cast_resolve(t, P0, n, &[obj(ch)]);
            offers(
                t,
                &[obj(ch), obj(sark), obj(giant)],
                &[obj(white), obj(karn), obj(ench), pl(P1)],
            );
            assert_eq!(hurts(t, &[obj(ch), obj(sark), pl(P1)]), vec![5, 0, 0]);
            assert!(asked_yes_no(t));
            assert!(is_in(t, shock, Zone::Graveyard(P0)), "discarded");
            assert_eq!(t.hand_size(P0), 1, "drew");
            // Declined.
            *t = TestGame::new(2);
            let (ch, _, _, shock) = setup(t);
            t.answer_yes(P0, false);
            cast_resolve(t, P0, n, &[obj(ch)]);
            assert!(asked_yes_no(t) && is_in(t, shock, Zone::Hand(P0)));
            assert_eq!(t.hand_size(P0), 1);
            // A red planeswalker that isn't a Chandra, and a red creature.
            *t = TestGame::new(2);
            let (_, sark, _, shock) = setup(t);
            let red = t.battlefield(P1, "Fusion Elemental");
            cast_resolve(t, P0, n, &[obj(sark)]);
            cast_resolve(t, P0, n, &[obj(red)]);
            assert_eq!(hurts(t, &[obj(sark), obj(red)]), vec![5, 5]);
            assert!(!asked_yes_no(t), "not a Chandra planeswalker");
            assert!(is_in(t, shock, Zone::Hand(P0)));
        }),
    ]);
}
