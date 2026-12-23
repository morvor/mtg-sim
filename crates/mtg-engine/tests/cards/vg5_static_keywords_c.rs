//! Structure-coverage tests (item `verified-gap-5`, chunk 2): static abilities that grant
//! keywords or quoted abilities — Auras and Equipment, group grants on spells and
//! creatures, level symbols — each alone keeping a round-trip card from being verified.
//! Each case checks the affected objects with the condition true and false, decoys for
//! every qualifier, and uses the granted ability in play.

use super::vg5_common::*;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{CardType, Color};
use mtg_engine::*;

use KeywordKind as K;

/// The number of activated abilities `id` has.
pub fn abilities(t: &mut TestGame, id: ObjectId) -> usize {
    t.g.recompute();
    t.obj_now(id)
        .chars
        .abilities
        .iter()
        .filter(|a| matches!(a.kind, ability::AbilityKind::Activated(_)))
        .count()
}

/// `p` activates the last activated ability of `id` (the granted one), which must exist and
/// which only `id`'s controller can activate; whether that was legal.
pub fn use_last(t: &mut TestGame, p: PlayerId, id: ObjectId, targets: &[Entity]) -> bool {
    let n = abilities(t, id);
    assert!(n > 0, "it has an activated ability");
    if t.obj_now(id).controller == p {
        let q = if p == P0 { P1 } else { P0 };
        assert!(t.activate(q, id, n - 1, &[]).is_err(), "not {q:?}'s");
    }
    let ok = t.activate(p, id, n - 1, targets).is_ok();
    if !ok {
        t.clear_answers();
    }
    ok
}

/// P0 can use the last activated ability of `id` in P1's turn, too.
pub fn at_instant_speed(t: &mut TestGame, id: ObjectId, targets: &[Entity]) {
    t.g.untap(id);
    t.set_step(P1, Step::Upkeep);
    assert!(use_last(t, P0, id, targets), "in P1's turn");
    t.resolve_all();
    t.set_step(P0, Step::PrecombatMain);
}

/// How many instances of the keyword `k` the object `id` has.
pub fn count_kw(t: &mut TestGame, id: ObjectId, k: KeywordKind) -> usize {
    t.g.recompute();
    t.obj_now(id)
        .chars
        .keywords()
        .filter(|x| x.kind == k)
        .count()
}

/// P0 attacks P1 with `attackers`: the blocks the engine offers P1 include every
/// (blocker, attacker) pair of `yes` and none of `no`. Stops in the declare blockers step,
/// with nothing blocked. (One combat a turn.)
#[track_caller]
fn blocks(
    t: &mut TestGame,
    attackers: &[ObjectId],
    yes: &[(ObjectId, ObjectId)],
    no: &[(ObjectId, ObjectId)],
) {
    let a: Vec<_> = attackers.iter().map(|c| (*c, pl(P1))).collect();
    declare(t, &a);
    let turn = t.g.turn.number;
    t.advance_to(P0, Step::DeclareBlockers);
    assert_eq!(t.g.turn.number, turn, "they attack this turn");
    let o = t
        .asked()
        .into_iter()
        .rev()
        .find_map(|(p, d)| match d {
            Decision::DeclareBlockers { options } if p == P1 => Some(options),
            _ => None,
        })
        .expect("P1 declares blockers");
    let can = |b: ObjectId, a: ObjectId| o.iter().any(|(x, v)| *x == b && v.contains(&a));
    for (b, a) in yes {
        assert!(can(*b, *a), "{b:?} can block {a:?}");
    }
    for (b, a) in no {
        assert!(!can(*b, *a), "{b:?} can't block {a:?}");
    }
}

/// P1 attacks P0 with `attacker`, blocked by P0's `blocker`; the combat runs to its end.
fn defend(t: &mut TestGame, attacker: ObjectId, blocker: ObjectId) {
    t.set_step(P1, Step::PrecombatMain);
    t.attack(&[(attacker, pl(P0))], &[(blocker, attacker)]);
    t.resolve_all();
    assert_eq!(t.life(P0), 20, "blocked");
}

/// Asserts that `p`'s most recent target choice offered every one of `yes`, none of `no`.
pub fn offers_to(t: &TestGame, p: PlayerId, yes: &[ObjectId], no: &[ObjectId]) {
    let o = target_choices(t, p).pop().expect("no target choice");
    for e in yes {
        assert!(o.contains(&obj(*e)), "{e:?} is a legal target");
    }
    for e in no {
        assert!(!o.contains(&obj(*e)), "{e:?} isn't a legal target");
    }
}

/// `p` casts `name` (paid with the lands `pay` adds) at `target`; it stays on the stack.
pub fn cast_at(t: &mut TestGame, p: PlayerId, name: &str, target: Entity) -> ObjectId {
    let c = pay(t, p, name);
    t.cast(p, c).target(target).go()
}

/// The number of untapped lands `p` controls.
pub fn free(t: &TestGame, p: PlayerId) -> usize {
    t.g.permanents()
        .filter(|o| o.controller == p && o.is(CardType::Land) && !o.tapped)
        .count()
}

/// The mana of type `m` in P0's pool (P1 has none).
pub fn pool(t: &TestGame, m: ManaType) -> u32 {
    assert_eq!(t.g.player(P1).mana_pool.total(), 0, "P1's mana");
    t.g.player(P0).mana_pool.count(m) as u32
}

/// The colors of `id`.
fn colors(t: &mut TestGame, id: ObjectId) -> Vec<Color> {
    t.g.recompute();
    t.obj_now(id).chars.colors.iter().collect()
}

/// Levels `id` up `n` times, each paid with `cost` lands of the kinds given.
fn level_up(t: &mut TestGame, id: ObjectId, n: usize, cost: &[&str]) {
    for _ in 0..n {
        for l in &cost[1..] {
            t.battlefield(P0, l);
        }
        assert!(t.activate(P0, id, 0, &[]).is_err(), "one mana short");
        t.battlefield(P0, cost[0]);
        t.activate(P0, id, 0, &[]).expect("level up");
        assert_eq!(free(t, P0), 0, "the level up cost is paid");
        t.resolve_all();
    }
    t.g.recompute();
}

#[test]
fn static_keyword_auras_conditional() {
    cr!("604.2", "611.3a", "303.4e", "702.2b", "702.7b", "702.19b", "702.20b", "702.18a");
    cases(&[
        // "Enchanted creature has deathtouch as long as you control a green or blue
        // permanent."
        ("Sultai Runemark", |t, n| {
            let w = t.battlefield(P0, "Memnite");
            let other = t.battlefield(P0, "Memnite");
            on(t, n, w);
            assert_eq!([pt(t, w), pt(t, other)], [(3, 3), (1, 1)]);
            let wurm = t.battlefield(P1, "Craw Wurm");
            t.battlefield(P1, "Merfolk of the Pearl Trident");
            t.battlefield(P0, "Raging Goblin");
            t.lands(P0, "Forest", 1);
            t.lands(P0, "Island", 1);
            assert!(
                !kw(t, w, K::Deathtouch),
                "an opponent's; a red and a black one; lands are colorless"
            );
            let g = t.battlefield(P0, "Exploration");
            assert!(kw(t, w, K::Deathtouch), "a green enchantment");
            kill(t, g);
            assert!(!kw(t, w, K::Deathtouch));
            t.battlefield(P0, "Merfolk of the Pearl Trident");
            assert!(kw(t, w, K::Deathtouch), "a blue creature");
            assert!(!kw(t, other, K::Deathtouch), "only the enchanted creature");
            // 3 damage to the 6/4.
            t.attack(&[(w, pl(P1))], &[(wurm, w)]);
            t.resolve_all();
            assert!(!t.on_battlefield(wurm), "deathtouch");
            // "You" is the Aura's controller, not the creature's.
            *t = TestGame::new(2);
            let c = t.battlefield(P1, "Memnite");
            let a = on(t, n, c);
            t.battlefield(P1, "Exploration");
            assert!(!kw(t, c, K::Deathtouch), "the creature's controller's");
            t.battlefield(P0, "Exploration");
            assert!(kw(t, c, K::Deathtouch));
            kill(t, a);
            assert!(!kw(t, c, K::Deathtouch), "without the Aura");
        }),
        // "Enchanted creature has first strike as long as it's blocking and you control a
        // snow land."
        ("Snow Devil", |t, n| {
            for snow in [false, true] {
                *t = TestGame::new(2);
                let c = t.battlefield(P0, "Hill Giant");
                on(t, n, c);
                let other = t.battlefield(P0, "Hill Giant");
                works(t, c, &[K::Flying]);
                let x = t.battlefield(P1, "Hill Giant");
                t.battlefield(P1, "Snow-Covered Island");
                t.battlefield(P0, "Boreal Druid");
                t.battlefield(P0, "Island");
                if snow {
                    t.battlefield(P0, "Snow-Covered Island");
                }
                assert!(!kw(t, c, K::FirstStrike), "not blocking");
                t.set_step(P1, Step::PrecombatMain);
                declare(t, &[(x, pl(P0))]);
                block(t, P0, &[(c, x)]);
                t.advance_to(P1, Step::DeclareBlockers);
                assert!(t.g.combat.as_ref().unwrap().is_blocked(x));
                assert_eq!(kw(t, c, K::FirstStrike), snow, "blocking");
                assert!(!kw(t, other, K::FirstStrike), "not enchanted");
                t.advance_to(P1, Step::PostcombatMain);
                assert!(!t.on_battlefield(x), "3 damage to a 3/3");
                assert_eq!(t.on_battlefield(c), snow, "first strike saves it");
                if snow {
                    assert!(!kw(t, c, K::FirstStrike), "no longer blocking");
                }
            }
            // Attacking isn't blocking.
            *t = TestGame::new(2);
            let c = t.battlefield(P0, "Hill Giant");
            on(t, n, c);
            t.battlefield(P0, "Snow-Covered Island");
            declared(t, &[c]);
            assert!(!kw(t, c, K::FirstStrike), "attacking");
        }),
        // "Threshold — Enchanted creature has shroud as long as there are seven or more
        // cards in your graveyard."
        ("Aboshan's Desire", |t, n| {
            let c = t.battlefield(P0, "Hill Giant");
            let other = t.battlefield(P0, "Hill Giant");
            let a = on(t, n, c);
            works(t, c, &[K::Flying]);
            for _ in 0..6 {
                t.graveyard(P0, "Forest");
            }
            for _ in 0..7 {
                t.graveyard(P1, "Forest");
            }
            assert!(!kw(t, c, K::Shroud), "six in yours, seven in an opponent's");
            // The seventh card is the Shock P0 casts at the Giant: 2 damage.
            cast_at(t, P0, "Shock", obj(c));
            offers_to(t, P0, &[c, other], &[]);
            t.resolve_all();
            assert_eq!(damage(t, c), 2);
            assert!(kw(t, c, K::Shroud), "seven cards");
            assert!(!kw(t, other, K::Shroud));
            t.graveyard(P0, "Forest");
            assert!(kw(t, c, K::Shroud), "eight cards");
            // Neither player can target it, and the Aura stays.
            cast_at(t, P0, "Giant Growth", obj(other));
            offers_to(t, P0, &[other], &[c]);
            cast_at(t, P1, "Shock", obj(other));
            offers_to(t, P1, &[other], &[c]);
            t.resolve_all();
            assert!(t.on_battlefield(a));
            kill(t, a);
            assert!(!kw(t, c, K::Shroud), "without the Aura");
        }),
        // "Enchanted creature has trample as long as you control a blue or red permanent."
        ("Temur Runemark", |t, n| {
            let w = t.battlefield(P0, "Memnite");
            let other = t.battlefield(P0, "Memnite");
            let a = on(t, n, w);
            assert_eq!([pt(t, w), pt(t, other)], [(3, 3), (1, 1)]);
            let lion = t.battlefield(P1, "Savannah Lions");
            t.battlefield(P1, "Raging Goblin");
            t.battlefield(P1, "Merfolk of the Pearl Trident");
            t.battlefield(P0, "Walking Corpse");
            t.lands(P0, "Mountain", 1);
            assert!(!kw(t, w, K::Trample), "opponents'; green and black ones");
            let r = t.battlefield(P0, "Raging Goblin");
            assert!(kw(t, w, K::Trample), "a red creature");
            kill(t, r);
            assert!(!kw(t, w, K::Trample));
            t.battlefield(P0, "Propaganda");
            assert!(kw(t, w, K::Trample), "a blue enchantment");
            assert!(!kw(t, other, K::Trample));
            // The 3/3 assigns 1 to the 2/1 and 2 to the player.
            t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![1, 2]));
            t.attack(&[(w, pl(P1))], &[(lion, w)]);
            t.resolve_all();
            assert_eq!(t.life(P1), 18);
            assert!(!t.on_battlefield(lion));
            after_turn(t);
            kill(t, a);
            assert!(!kw(t, w, K::Trample), "without the Aura");
        }),
        // "Enchanted creature has vigilance as long as you control a black or green
        // permanent."
        ("Abzan Runemark", |t, n| {
            for ok in [None, Some("Walking Corpse"), Some("Exploration")] {
                *t = TestGame::new(2);
                let w = t.battlefield(P0, "Memnite");
                let other = t.battlefield(P0, "Memnite");
                let a = on(t, n, w);
                assert_eq!([pt(t, w), pt(t, other)], [(3, 3), (1, 1)]);
                t.battlefield(P1, "Walking Corpse");
                t.battlefield(P1, "Exploration");
                t.battlefield(P0, "Raging Goblin");
                t.lands(P0, "Swamp", 1);
                if let Some(x) = ok {
                    t.battlefield(P0, x);
                }
                declared(t, &[w, other]);
                assert_eq!(tapped(t, w), ok.is_none(), "with {ok:?}");
                assert!(tapped(t, other), "only the enchanted creature");
                kill(t, a);
                assert!(!kw(t, w, K::Vigilance), "without the Aura");
            }
        }),
    ]);
}

#[test]
fn static_keyword_auras() {
    cr!("604.2", "702.7b", "702.9b", "702.14c", "702.16b", "702.16e", "702.16f", "702.20b");
    cases(&[
        // "Enchanted creature has flying, first strike, and vigilance."
        ("Asha's Favor", |t, n| {
            let c = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Grizzly Bears");
            let a = on(t, n, c);
            let ground = t.battlefield(P1, "Hill Giant");
            let drake = t.battlefield(P1, "Wind Drake");
            declare(t, &[(c, pl(P1)), (other, pl(P1))]);
            block(t, P1, &[(drake, c)]);
            t.advance_to(P0, Step::DeclareBlockers);
            assert!(!t.g.can_block(ground, c), "flying");
            assert!(t.g.can_block(ground, other));
            assert!(!tapped(t, c), "vigilance");
            assert!(tapped(t, other));
            t.advance_to(P0, Step::PostcombatMain);
            assert!(!t.on_battlefield(drake), "2 first-strike damage to the 2/2");
            assert!(t.on_battlefield(c), "it dealt no damage back");
            assert_eq!(damage(t, c), 0);
            assert!(kw(t, c, K::FirstStrike) && !kw(t, c, K::DoubleStrike));
            kill(t, a);
            for k in [K::Flying, K::FirstStrike, K::Vigilance] {
                assert!(!kw(t, c, k), "without the Aura");
            }
        }),
        // "Enchanted creature has protection from creatures."
        ("Unquestioned Authority", |t, n| {
            let c = t.battlefield(P0, "Hill Giant");
            let other = t.battlefield(P0, "Hill Giant");
            let hand = t.hand_size(P0);
            cast_resolve(t, P0, n, &[obj(c)]);
            assert_eq!(t.hand_size(P0), hand + 1, "drew a card");
            assert!(kw(t, c, K::Protection) && !kw(t, other, K::Protection));
            // Abilities of creatures can't target it; an instant can.
            let sorcerer = t.battlefield(P1, "Prodigal Sorcerer");
            t.activate(P1, sorcerer, 0, &[obj(other)]).unwrap();
            offers_to(t, P1, &[other], &[c]);
            cast_at(t, P1, "Shock", obj(c));
            t.resolve_all();
            assert_eq!((damage(t, c), damage(t, other)), (2, 1));
            // No creature can block it.
            let wurm = t.battlefield(P1, "Craw Wurm");
            blocks(t, &[c, other], &[(wurm, other)], &[(wurm, c)]);
            // Damage from creatures is prevented.
            *t = TestGame::new(2);
            let c = t.battlefield(P0, "Hill Giant");
            let a = on(t, n, c);
            let wurm = t.battlefield(P1, "Craw Wurm");
            defend(t, wurm, c);
            assert!(t.on_battlefield(c), "6 damage prevented");
            assert_eq!((damage(t, c), damage(t, wurm)), (0, 3));
            kill(t, a);
            assert!(!kw(t, c, K::Protection), "without the Aura");
        }),
        // "Enchanted creature has swampwalk."
        ("Leshrac's Rite", |t, n| {
            for swamp in [false, true] {
                *t = TestGame::new(2);
                let c = t.battlefield(P0, "Hill Giant");
                let other = t.battlefield(P0, "Hill Giant");
                let a = on(t, n, c);
                t.lands(P0, "Swamp", 1);
                t.lands(P1, "Island", 1);
                if swamp {
                    t.lands(P1, "Swamp", 1);
                }
                let b = t.battlefield(P1, "Craw Wurm");
                if swamp {
                    blocks(t, &[c, other], &[(b, other)], &[(b, c)]);
                } else {
                    blocks(t, &[c, other], &[(b, other), (b, c)], &[]);
                }
                kill(t, a);
                assert!(!kw(t, c, K::Landwalk), "without the Aura");
            }
        }),
    ]);
}

#[test]
fn static_quoted_abilities_of_auras_on_creatures() {
    cr!("303.4e", "105.3", "602.2b", "603.2", "508.3a", "514.2");
    cases(&[
        // "Enchanted creature has "{2}{U}: Target creature becomes the color of your
        // choice until end of turn.""
        ("Sisay's Ingenuity", |t, n| {
            let c = t.battlefield(P0, "Hill Giant");
            let other = t.battlefield(P0, "Hill Giant");
            let a = on(t, n, c);
            assert_eq!((abilities(t, c), abilities(t, other)), (1, 0));
            let bears = t.battlefield(P1, "Grizzly Bears");
            let more = t.battlefield(P1, "Grizzly Bears");
            let stone = t.battlefield(P1, "Sol Ring");
            t.lands(P0, "Island", 1);
            t.lands(P0, "Wastes", 1);
            assert!(!use_last(t, P0, c, &[obj(bears)]), "one mana short");
            t.lands(P0, "Wastes", 1);
            // Red chosen (options in the order white, blue, black, red, green).
            t.answer(P0, DecisionKind::Option, Answer::Index(3));
            assert!(use_last(t, P0, c, &[obj(bears)]));
            offers(t, &[obj(bears), obj(c), obj(other)], &[obj(stone), pl(P1)]);
            assert_eq!(free(t, P0), 0, "{{2}}{{U}} paid");
            assert!(!tapped(t, c), "no tap symbol in the cost");
            t.resolve_all();
            assert_eq!(last_options(t).len(), 5, "the five colors");
            assert_eq!(colors(t, bears), [Color::Red], "no longer green");
            assert_eq!(colors(t, more), [Color::Green], "not the target");
            after_turn(t);
            assert_eq!(colors(t, bears), [Color::Green], "until end of turn");
            kill(t, a);
            assert_eq!(abilities(t, c), 0, "without the Aura");
            // On an opponent's creature, only that opponent can activate it.
            on(t, n, bears);
            t.lands(P0, "Island", 3);
            t.lands(P1, "Island", 3);
            assert!(!use_last(t, P0, bears, &[obj(c)]), "not its controller");
            assert!(use_last(t, P1, bears, &[obj(c)]));
        }),
        // "Enchanted creature has "Whenever this creature attacks, you may tap or untap
        // target permanent.""
        ("Ghostly Touch", |t, n| {
            // Tap (option 0), untap (option 1), declined.
            for mode in 0..3 {
                *t = TestGame::new(2);
                let c = t.battlefield(P0, "Hill Giant");
                on(t, n, c);
                let up = t.battlefield(P1, "Sol Ring");
                let down = t.battlefield(P0, "Island");
                t.g.tap(down);
                let card = t.graveyard(P1, "Grizzly Bears");
                t.answer_yes(P0, mode < 2);
                t.answer(P0, DecisionKind::Option, Answer::Index(mode % 2));
                t.answer_targets(P0, &[obj(if mode == 1 { down } else { up })]);
                declared(t, &[c]);
                offers(t, &[obj(up), obj(down), obj(c)], &[obj(card), pl(P1)]);
                assert_eq!(tapped(t, up), mode == 0, "tapped only in mode 0");
                assert_eq!(tapped(t, down), mode != 1, "untapped only in mode 1");
            }
            // Another creature's attack doesn't trigger it.
            *t = TestGame::new(2);
            let c = t.battlefield(P0, "Hill Giant");
            on(t, n, c);
            let other = t.battlefield(P0, "Hill Giant");
            t.battlefield(P1, "Sol Ring");
            declared(t, &[other]);
            assert!(target_choices(t, P0).is_empty(), "no trigger");
            // Nor does its own without the Aura.
            *t = TestGame::new(2);
            let c = t.battlefield(P0, "Hill Giant");
            let a = on(t, n, c);
            t.battlefield(P1, "Sol Ring");
            kill(t, a);
            declared(t, &[c]);
            assert!(target_choices(t, P0).is_empty(), "without the Aura");
        }),
    ]);
}

#[test]
fn static_quoted_abilities_of_auras_on_lands() {
    cr!("303.4e", "602.2b", "605.3b", "702.10b", "702.19b", "514.2");
    cases(&[
        // "Enchanted land has "{T}: Add {G}{G}.""
        ("Find the Path", |t, n| {
            let l = t.battlefield(P0, "Mountain");
            let other = t.battlefield(P0, "Mountain");
            cast_resolve(t, P0, n, &[obj(l)]);
            assert!(
                mtg_engine::dungeons::marker(&t.g, P0).is_some(),
                "ventured into a dungeon"
            );
            assert_eq!((abilities(t, l), abilities(t, other)), (2, 1));
            // (It may have been tapped to cast the Aura.)
            t.g.untap(l);
            assert!(use_last(t, P0, l, &[]));
            assert_eq!(t.stack_len(), 0, "a mana ability");
            assert_eq!((pool(t, ManaType::G), pool(t, ManaType::R)), (2, 0));
            assert!(tapped(t, l));
            assert!(!use_last(t, P0, l, &[]), "already tapped");
            // It keeps its own ability, and loses the granted one with the Aura.
            t.g.untap(l);
            t.activate(P0, l, 0, &[]).unwrap();
            assert_eq!(pool(t, ManaType::R), 1);
            at_instant_speed(t, l, &[]);
            assert_eq!(pool(t, ManaType::G), 4);
            let a = t.named_on_battlefield(n)[0];
            kill(t, a);
            assert_eq!(abilities(t, l), 1, "without the Aura");
        }),
        // "Enchanted land has "{T}: Tap target creature.""
        ("Debtor's Pulpit", |t, n| {
            let l = t.battlefield(P0, "Plains");
            let other = t.battlefield(P0, "Plains");
            let a = on(t, n, l);
            assert_eq!((abilities(t, l), abilities(t, other)), (2, 1));
            let theirs = t.battlefield(P1, "Hill Giant");
            let mine = t.battlefield(P0, "Hill Giant");
            let ring = t.battlefield(P1, "Sol Ring");
            assert!(use_last(t, P0, l, &[obj(theirs)]));
            offers(
                t,
                &[obj(theirs), obj(mine)],
                &[obj(ring), obj(other), pl(P1)],
            );
            assert!(tapped(t, l), "the cost");
            t.resolve_all();
            assert!(tapped(t, theirs));
            assert!(!tapped(t, mine));
            assert!(!use_last(t, P0, l, &[obj(mine)]), "the land is tapped");
            kill(t, a);
            assert_eq!(abilities(t, l), 1, "without the Aura");
            // On an opponent's land, only that opponent can activate it.
            let l = t.battlefield(P1, "Plains");
            on(t, n, l);
            assert!(!use_last(t, P0, l, &[obj(mine)]), "not its controller");
            assert!(use_last(t, P1, l, &[obj(mine)]));
        }),
        // "Enchanted land has "{T}: Target creature gains haste until end of turn.""
        ("Racecourse Fury", |t, n| {
            let l = t.battlefield(P0, "Mountain");
            let other = t.battlefield(P0, "Mountain");
            let a = on(t, n, l);
            assert_eq!((abilities(t, l), abilities(t, other)), (2, 1));
            let c = t.battlefield_sick(P0, "Hill Giant");
            let sick = t.battlefield_sick(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Grizzly Bears");
            let ring = t.battlefield(P1, "Sol Ring");
            assert!(!t.g.can_attack(c));
            assert!(use_last(t, P0, l, &[obj(c)]));
            offers(t, &[obj(c), obj(theirs)], &[obj(ring), obj(l), pl(P1)]);
            assert!(tapped(t, l), "the cost");
            t.resolve_all();
            assert!(!kw(t, c, K::Trample), "just haste");
            assert!(t.g.can_attack(c) && !t.g.can_attack(sick));
            attack_p1(t, &[c]);
            assert_eq!(t.life(P1), 17);
            after_turn(t);
            assert!(!kw(t, c, K::Haste), "until end of turn");
            at_instant_speed(t, l, &[obj(c)]);
            assert!(kw(t, c, K::Haste));
            kill(t, a);
            assert_eq!(abilities(t, l), 1, "without the Aura");
        }),
        // "Enchanted land has "{T}: Target creature gains trample and haste until end of
        // turn.""
        ("Footfall Crater", |t, n| {
            let l = t.battlefield(P0, "Mountain");
            let other = t.battlefield(P0, "Mountain");
            let a = on(t, n, l);
            assert_eq!((abilities(t, l), abilities(t, other)), (2, 1));
            let c = t.battlefield_sick(P0, "Hill Giant");
            let sick = t.battlefield_sick(P0, "Hill Giant");
            let theirs = t.battlefield(P1, "Savannah Lions");
            let ring = t.battlefield(P1, "Sol Ring");
            assert!(use_last(t, P0, l, &[obj(c)]));
            offers(t, &[obj(c), obj(theirs)], &[obj(ring), obj(l), pl(P1)]);
            assert!(tapped(t, l), "the cost");
            t.resolve_all();
            assert!(t.g.can_attack(c) && !t.g.can_attack(sick));
            // The 3/3 assigns 1 to the 2/1 and 2 to the player.
            t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![1, 2]));
            t.attack(&[(c, pl(P1))], &[(theirs, c)]);
            t.resolve_all();
            assert_eq!(t.life(P1), 18, "trample");
            assert!(!t.on_battlefield(theirs));
            after_turn(t);
            assert!(!kw(t, c, K::Haste) && !kw(t, c, K::Trample));
            at_instant_speed(t, l, &[obj(c)]);
            assert!(kw(t, c, K::Haste) && kw(t, c, K::Trample));
            kill(t, a);
            assert_eq!(abilities(t, l), 1, "without the Aura");
        }),
    ]);
}

#[test]
fn static_keywords_of_equipment() {
    cr!("301.5", "604.2", "702.3b", "702.7b", "702.9b", "702.14c", "702.17b", "702.21a");
    cases(&[
        // "Equipped creature has defender, flying, and first strike."
        ("Peregrine Mask", |t, n| {
            let c = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Grizzly Bears");
            let e = on(t, n, c);
            assert!(!t.g.can_attack(c) && t.g.can_attack(other), "defender");
            assert!(kw(t, c, K::Flying) && !kw(t, other, K::Flying));
            let drake = t.battlefield(P1, "Wind Drake");
            t.set_step(P1, Step::PrecombatMain);
            declare(t, &[(drake, pl(P0))]);
            block(t, P0, &[(c, drake)]);
            t.advance_to(P1, Step::DeclareAttackers);
            assert!(t.g.can_block(c, drake) && !t.g.can_block(other, drake));
            t.advance_to(P1, Step::PostcombatMain);
            assert!(!t.on_battlefield(drake), "2 first-strike damage to the 2/2");
            assert!(t.on_battlefield(c));
            assert_eq!((damage(t, c), t.life(P0)), (0, 20));
            assert!(kw(t, c, K::FirstStrike) && !kw(t, c, K::DoubleStrike));
            kill(t, e);
            for k in [K::Defender, K::Flying, K::FirstStrike] {
                assert!(!kw(t, c, k), "unequipped");
            }
        }),
        // "Equipped creature has flying and first strike."
        ("Bladed Pinions", |t, n| {
            let c = t.battlefield(P0, "Grizzly Bears");
            let other = t.battlefield(P0, "Grizzly Bears");
            let e = on(t, n, c);
            let drake = t.battlefield(P1, "Wind Drake");
            let ground = t.battlefield(P1, "Hill Giant");
            declare(t, &[(c, pl(P1)), (other, pl(P1))]);
            block(t, P1, &[(drake, c)]);
            t.advance_to(P0, Step::DeclareAttackers);
            assert!(!t.g.can_block(ground, c) && t.g.can_block(ground, other));
            t.advance_to(P0, Step::PostcombatMain);
            assert!(!t.on_battlefield(drake), "2 first-strike damage to the 2/2");
            assert!(t.on_battlefield(c));
            assert_eq!((damage(t, c), t.life(P1)), (0, 18));
            assert!(kw(t, c, K::FirstStrike) && !kw(t, c, K::DoubleStrike));
            kill(t, e);
            assert!(!kw(t, c, K::Flying) && !kw(t, c, K::FirstStrike));
        }),
        // "Equipped creature has flying and ward {4}."
        ("Winged Boots", |t, n| {
            // (mana P1 has for the ward cost, whether P1 pays): 3 of 3 damage on the 6/4
            // only when {4} is paid.
            for (mana, pays) in [(3, true), (4, false), (4, true)] {
                *t = TestGame::new(2);
                let c = t.battlefield(P0, "Craw Wurm");
                on(t, n, c);
                cast_at(t, P1, "Lightning Bolt", obj(c));
                t.lands(P1, "Wastes", mana);
                t.answer_yes(P1, pays);
                t.resolve_all();
                let paid = mana == 4 && pays;
                assert_eq!(damage(t, c), if paid { 3 } else { 0 }, "{mana} {pays}");
                assert_eq!(free(t, P1), if paid { 0 } else { mana });
                assert!(t.in_graveyard(P1, "Lightning Bolt"));
            }
            // An ability is countered too; the controller's own spell isn't, nor a spell
            // aimed at another creature.
            *t = TestGame::new(2);
            let c = t.battlefield(P0, "Craw Wurm");
            let other = t.battlefield(P0, "Craw Wurm");
            let e = on(t, n, c);
            let sorcerer = t.battlefield(P1, "Prodigal Sorcerer");
            t.activate(P1, sorcerer, 0, &[obj(c)]).unwrap();
            t.resolve_all();
            assert_eq!(damage(t, c), 0, "the ability is countered");
            cast_at(t, P0, "Shock", obj(c));
            cast_at(t, P1, "Shock", obj(other));
            t.resolve_all();
            assert_eq!((damage(t, c), damage(t, other)), (2, 2));
            let ground = t.battlefield(P1, "Hill Giant");
            let drake = t.battlefield(P1, "Wind Drake");
            blocks(
                t,
                &[c, other],
                &[(ground, other), (drake, c)],
                &[(ground, c)],
            );
            kill(t, e);
            assert!(!kw(t, c, K::Flying) && !kw(t, c, K::Ward), "unequipped");
        }),
        ("Winged Boots", |t, n| {
            ruling!(
                "Winged Boots",
                "each of those ward abilities will trigger. If that player doesn't pay for all of them, the spell will be countered"
            );
            // Two creatures with ward {4}, one spell: 4 mana doesn't save it, 8 does.
            for mana in [4, 8] {
                *t = TestGame::new(2);
                let a = t.battlefield(P0, "Craw Wurm");
                let b = t.battlefield(P0, "Craw Wurm");
                on(t, n, a);
                on(t, n, b);
                let c = pay(t, P1, "Reckless Spite");
                t.lands(P1, "Wastes", mana);
                t.cast(P1, c).targets(&[obj(a), obj(b)]).go();
                t.settle();
                assert_eq!(t.stack_len(), 3, "the spell and two ward triggers");
                t.answer_yes(P1, true).answer_yes(P1, true);
                t.resolve_all();
                assert_eq!(free(t, P1), 0);
                assert_eq!(t.on_battlefield(a), mana == 4);
                assert_eq!(t.on_battlefield(b), mana == 4);
            }
        }),
        // "Equipped creature has nonbasic landwalk."
        ("Trailblazer's Boots", |t, n| {
            for nonbasic in [false, true] {
                *t = TestGame::new(2);
                let c = t.battlefield(P0, "Hill Giant");
                let other = t.battlefield(P0, "Hill Giant");
                let e = on(t, n, c);
                t.battlefield(P0, "Azorius Guildgate");
                for l in ["Island", "Snow-Covered Island", "Wastes"] {
                    t.battlefield(P1, l);
                }
                if nonbasic {
                    t.battlefield(P1, "Azorius Guildgate");
                }
                let b = t.battlefield(P1, "Craw Wurm");
                if nonbasic {
                    blocks(t, &[c, other], &[(b, other)], &[(b, c)]);
                } else {
                    blocks(t, &[c, other], &[(b, other), (b, c)], &[]);
                }
                kill(t, e);
                assert!(!kw(t, c, K::Landwalk), "unequipped");
            }
        }),
    ]);
}

#[test]
fn static_quoted_abilities_of_equipment() {
    cr!("301.5", "602.2b", "602.5a", "702.17b", "701.57a");
    cases(&[
        // "Equipped creature has "{2}, {T}: Tap target creature.""
        ("Siren Song Lyre", |t, n| {
            let c = t.battlefield(P0, "Hill Giant");
            let other = t.battlefield(P0, "Hill Giant");
            let e = on(t, n, c);
            assert_eq!((abilities(t, c), abilities(t, other)), (1, 0));
            let theirs = t.battlefield(P1, "Craw Wurm");
            let ring = t.battlefield(P1, "Sol Ring");
            t.lands(P0, "Wastes", 1);
            t.lands(P1, "Wastes", 2);
            assert!(!use_last(t, P0, c, &[obj(theirs)]), "one mana short");
            t.lands(P0, "Wastes", 1);
            assert!(use_last(t, P0, c, &[obj(theirs)]));
            offers(t, &[obj(theirs), obj(other)], &[obj(ring), obj(e), pl(P1)]);
            assert!(tapped(t, c), "the cost");
            assert_eq!(free(t, P0), 0);
            t.resolve_all();
            assert!(tapped(t, theirs) && !tapped(t, other));
            t.g.untap(theirs);
            t.lands(P0, "Wastes", 2);
            at_instant_speed(t, c, &[obj(theirs)]);
            assert!(tapped(t, theirs));
            kill(t, e);
            assert_eq!(abilities(t, c), 0, "unequipped");
            // A creature that came under P0's control this turn can't pay {T}.
            let sick = t.battlefield_sick(P0, "Hill Giant");
            on(t, n, sick);
            t.lands(P0, "Wastes", 2);
            assert!(!use_last(t, P0, sick, &[obj(other)]), "summoning sick");
        }),
        // "Equipped creature has reach, "{2}, {T}: Tap target artifact or creature," and
        // "{8}, {T}: Discover 10.""
        ("Swashbuckler's Whip", |t, n| {
            let c = t.battlefield(P0, "Hill Giant");
            let other = t.battlefield(P0, "Hill Giant");
            let e = on(t, n, c);
            assert_eq!((abilities(t, c), abilities(t, other)), (2, 0));
            assert!(kw(t, c, K::Reach) && !kw(t, other, K::Reach));
            let drake = t.battlefield(P1, "Wind Drake");
            let ring = t.battlefield(P1, "Sol Ring");
            let ench = t.battlefield(P1, "Exploration");
            t.lands(P0, "Wastes", 1);
            assert!(t.activate(P0, c, 0, &[obj(ring)]).is_err(), "one short");
            t.lands(P1, "Wastes", 2);
            assert!(t.activate(P1, c, 0, &[obj(ring)]).is_err(), "P0's");
            t.clear_answers();
            t.lands(P0, "Wastes", 1);
            t.set_step(P1, Step::BeginningOfCombat);
            t.activate(P0, c, 0, &[obj(ring)]).unwrap();
            offers(t, &[obj(ring), obj(drake), obj(e)], &[obj(ench), pl(P1)]);
            assert_eq!(free(t, P0), 0);
            t.resolve_all();
            assert!(tapped(t, ring) && tapped(t, c));
            // Reach: it blocks the Drake.
            t.g.untap(c);
            t.set_step(P1, Step::PrecombatMain);
            declare(t, &[(drake, pl(P0))]);
            t.advance_to(P1, Step::DeclareAttackers);
            assert!(t.g.can_block(c, drake) && !t.g.can_block(other, drake));
            kill(t, e);
            assert_eq!(abilities(t, c), 0, "unequipped");
            assert!(!kw(t, c, K::Reach));
            // Discover 10: past a land and a card of mana value 11 to one of mana value
            // 10, cast for free or put into the hand.
            ruling!(
                "Swashbuckler's Whip",
                "The only optional part of the ability is whether you cast the exiled card or put it into your hand."
            );
            for cast in [true, false] {
                *t = TestGame::new(2);
                let c = t.battlefield(P0, "Hill Giant");
                on(t, n, c);
                let below = t.library_top(P0, "Grizzly Bears");
                t.library_top(P0, "Impervious Greatwurm");
                t.library_top(P0, "Darksteel Colossus");
                t.library_top(P0, "Forest");
                let size = t.library_size(P0);
                t.lands(P1, "Wastes", 8);
                t.lands(P0, "Wastes", 7);
                assert!(!use_last(t, P0, c, &[]), "one mana short");
                t.lands(P0, "Wastes", 1);
                t.set_step(P0, Step::End);
                assert!(use_last(t, P0, c, &[]));
                assert_eq!(free(t, P0), 0);
                assert!(tapped(t, c));
                t.answer_yes(P0, cast);
                t.resolve_all();
                assert_eq!(count_named(t, P0, "Impervious Greatwurm"), cast as usize);
                assert_eq!(t.in_hand(P0, "Impervious Greatwurm"), !cast);
                assert_eq!(t.library_size(P0), size - 1);
                assert_eq!(top(t, P0), below, "the others are on the bottom");
                let mut bottom: Vec<_> = t.g.player(P0).library[..2]
                    .iter()
                    .map(|c| t.g.obj(*c).chars.name.to_string())
                    .collect();
                bottom.sort();
                assert_eq!(bottom, ["Darksteel Colossus", "Forest"]);
            }
        }),
    ]);
}

#[test]
fn static_granted_upkeep_cascade_and_shroud() {
    cr!("604.2", "611.3a", "702.24a", "702.24b", "702.85a", "702.18a");
    cases(&[
        // "Green creatures have "Cumulative upkeep {1}.""
        ("Breath of Dreams", |t, n| {
            // P1 controls the enchantment (and pays its own upkeep, {U} and then {U}{U});
            // P0's Bears cost P0 {1}, then {2}.
            let e = t.battlefield(P1, n);
            t.lands(P1, "Island", 2);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let giant = t.battlefield(P0, "Hill Giant");
            let ench = t.battlefield(P0, "Exploration");
            assert!(kw(t, bears, K::CumulativeUpkeep));
            assert!(!kw(t, giant, K::CumulativeUpkeep), "a red creature");
            assert!(!kw(t, ench, K::CumulativeUpkeep), "a green noncreature");
            t.lands(P0, "Wastes", 2);
            for (age, left) in [(1, 1), (2, 0)] {
                t.advance_to(P1, Step::Upkeep);
                t.answer_yes(P1, true);
                t.resolve_all();
                assert!(t.on_battlefield(e));
                t.advance_to(P0, Step::Upkeep);
                t.settle();
                assert_eq!(t.stack_len(), 1, "only the Bears' trigger");
                t.answer_yes(P0, true);
                t.resolve_all();
                assert!(t.on_battlefield(bears), "paid");
                assert_eq!(t.counters(bears, "age"), age);
                assert_eq!(free(t, P0), left, "{{1}} for each age counter");
            }
            // P1 doesn't pay the third time, so the Bears lose the ability.
            t.advance_to(P1, Step::Upkeep);
            t.answer_yes(P1, false);
            t.resolve_all();
            assert!(!t.on_battlefield(e));
            assert!(!kw(t, bears, K::CumulativeUpkeep));
            // Sacrificed when P0 declines although it could pay.
            *t = TestGame::new(2);
            t.battlefield(P1, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.lands(P0, "Wastes", 1);
            t.set_step(P1, Step::PostcombatMain);
            t.advance_to(P0, Step::Upkeep);
            t.answer_yes(P0, false);
            t.resolve_all();
            assert_eq!(free(t, P0), 1);
            assert!(!t.on_battlefield(bears), "not paid");
            // The enchantment's controller's green creatures have it as well.
            *t = TestGame::new(2);
            t.battlefield(P0, n);
            let mine = t.battlefield(P0, "Grizzly Bears");
            assert!(kw(t, mine, K::CumulativeUpkeep));
        }),
        ("Breath of Dreams", |t, n| {
            ruling!(
                "Breath of Dreams",
                "each cumulative upkeep ability will count the total number of age counters on the permanent at the time that ability resolves"
            );
            // Two instances of cumulative upkeep {1}: the first to resolve costs {1}, the
            // second {2}.
            t.battlefield(P1, n);
            t.battlefield(P1, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            t.lands(P0, "Wastes", 4);
            t.set_step(P1, Step::PostcombatMain);
            t.advance_to(P0, Step::Upkeep);
            t.settle();
            assert_eq!(t.stack_len(), 2, "each triggers separately");
            t.answer_yes(P0, true).answer_yes(P0, true);
            t.resolve_all();
            assert!(t.on_battlefield(bears));
            assert_eq!(t.counters(bears, "age"), 2);
            assert_eq!(free(t, P0), 1, "{{1}} and {{2}} paid");
        }),
        // "Instant and sorcery spells you cast from your hand have cascade."
        ("Quandrix, the Proof", |t, n| {
            let q = t.battlefield(P0, n);
            // Divination (a sorcery, mana value 3): past a land and a card of mana value 3
            // to the Bears.
            let below = t.library_top(P0, "Craw Wurm");
            t.library_top(P0, "Grizzly Bears");
            t.library_top(P0, "Trained Armodon");
            t.library_top(P0, "Forest");
            let c = pay(t, P0, "Divination");
            let s = t.cast(P0, c).go();
            assert_eq!(count_kw(t, s, K::Cascade), 1);
            t.settle();
            assert_eq!(t.stack_len(), 2, "the spell and the cascade trigger");
            ruling!(
                "Quandrix, the Proof",
                "meaning that it resolves before that spell. If you end up casting the exiled card, it will go on the stack above the spell with cascade"
            );
            t.answer_yes(P0, true);
            t.resolve();
            assert_eq!(t.stack_len(), 2, "the Bears spell above Divination");
            assert_eq!(t.g.stack[0], s);
            assert_eq!(top(t, P0), below, "the others are on the bottom");
            t.resolve_all();
            assert_eq!(count_named(t, P0, "Grizzly Bears"), 1, "cast for free");
            // An instant, too; the card found needn't be cast.
            let below = t.library_top(P0, "Craw Wurm");
            t.library_top(P0, "Raging Goblin");
            let c = pay(t, P0, "Think Twice");
            let s = t.cast(P0, c).go();
            assert_eq!(count_kw(t, s, K::Cascade), 1);
            t.settle();
            t.answer_yes(P0, false);
            t.resolve();
            assert_eq!(count_named(t, P0, "Raging Goblin"), 0, "declined");
            assert_eq!(top(t, P0), below);
            t.resolve_all();
            // Not cast from the hand (flashback), a creature spell, an opponent's spell.
            let gy = t.graveyard(P0, "Think Twice");
            t.lands(P0, "Island", 3);
            let s = t
                .cast(P0, gy)
                .method(mtg_engine::object::CastMethod::Keyword(K::Flashback))
                .go();
            assert_eq!(count_kw(t, s, K::Cascade), 0, "from the graveyard");
            t.settle();
            assert_eq!(t.stack_len(), 1, "no trigger");
            t.resolve_all();
            let c = pay(t, P0, "Hill Giant");
            let s = t.cast(P0, c).go();
            assert_eq!(count_kw(t, s, K::Cascade), 0, "a creature spell");
            t.resolve_all();
            let s = cast_at(t, P1, "Shock", pl(P0));
            assert_eq!(count_kw(t, s, K::Cascade), 0, "an opponent's");
            t.resolve_all();
            kill(t, q);
            let s = cast_at(t, P0, "Shock", pl(P1));
            assert_eq!(count_kw(t, s, K::Cascade), 0, "without Quandrix");
        }),
        // "Legendary Snakes you control have shroud."
        ("Kashi-Tribe Elite", |t, n| {
            let elite = t.battlefield(P0, n);
            let sachi = t.battlefield(P0, "Sachi, Daughter of Seshiro");
            let dog = t.battlefield(P0, "Isamaru, Hound of Konda");
            let theirs = t.battlefield(P1, "Sachi, Daughter of Seshiro");
            // Neither its controller nor an opponent can target the legendary Snake.
            for p in [P0, P1] {
                cast_at(t, p, "Giant Growth", obj(dog));
                offers_to(t, p, &[elite, dog, theirs], &[sachi]);
                t.resolve_all();
            }
            kill(t, elite);
            cast_at(t, P1, "Giant Growth", obj(sachi));
            t.resolve_all();
            assert_eq!(pt(t, sachi), (4, 6), "a target without the Elite");
        }),
    ]);
}

#[test]
fn static_level_symbols() {
    cr!(
        "702.87a", "702.87b", "711.2a", "711.2b", "711.5", "613.4b", "702.7b", "702.9b", "702.15b",
        "702.19b", "702.20b"
    );
    cases(&[
        // "Level up {2} ... LEVEL 5+ 5/5 First strike"
        ("Caravan Escort", |t, n| {
            let c = t.battlefield(P0, n);
            assert_eq!(pt(t, c), (1, 1));
            level_up(t, c, 4, &["Wastes", "Wastes"]);
            assert_eq!(t.counters(c, "level"), 4);
            assert_eq!(pt(t, c), (2, 2), "LEVEL 1-4");
            assert!(!kw(t, c, K::FirstStrike));
            level_up(t, c, 1, &["Wastes", "Wastes"]);
            assert_eq!(pt(t, c), (5, 5), "LEVEL 5+");
            let second = t.battlefield(P0, n);
            assert!(pt(t, second) == (1, 1) && !kw(t, second, K::FirstStrike));
            assert!(kw(t, c, K::FirstStrike));
            // First strike: it kills a 5/4 that would have killed it.
            let x = t.battlefield(P1, "Durkwood Boars");
            on(t, "Bonesplitter", x);
            assert_eq!(pt(t, x), (6, 4));
            t.attack(&[(c, pl(P1))], &[(x, c)]);
            t.resolve_all();
            assert!(!t.on_battlefield(x) && t.on_battlefield(c));
            assert_eq!(damage(t, c), 0);
            // A sixth counter changes nothing; without counters it's a 1/1 again.
            t.g.add_counters(obj(c), "level", 1, None);
            assert_eq!(pt(t, c), (5, 5));
            ruling!(
                "Caravan Escort",
                "or loses level counters for some reason (such as Vampire Hexmage), its level is changed accordingly"
            );
            let hex = t.battlefield(P1, "Vampire Hexmage");
            t.activate(P1, hex, 0, &[obj(c)]).unwrap();
            t.resolve_all();
            assert_eq!(t.counters(c, "level"), 0);
            assert_eq!(pt(t, c), (1, 1));
            assert!(!kw(t, c, K::FirstStrike));
        }),
        // "Level up {3} ... LEVEL 3+ 4/2 Flying"
        ("Skywatcher Adept", |t, n| {
            let c = t.battlefield(P0, n);
            assert!(!kw(t, c, K::Flying), "level 0");
            level_up(t, c, 2, &["Wastes", "Wastes", "Wastes"]);
            assert_eq!(pt(t, c), (2, 2), "LEVEL 1-2");
            level_up(t, c, 1, &["Wastes", "Wastes", "Wastes"]);
            assert_eq!(pt(t, c), (4, 2), "LEVEL 3+");
            assert_eq!(count_kw(t, c, K::Flying), 1, "only the third box's flying");
            level_up(t, c, 1, &["Wastes", "Wastes", "Wastes"]);
            assert_eq!(pt(t, c), (4, 2), "level 4");
            let second = t.battlefield(P0, n);
            assert!(pt(t, second) == (1, 1) && !kw(t, second, K::Flying));
            assert!(kw(t, c, K::Flying));
            let other = t.battlefield(P0, "Hill Giant");
            let g = t.battlefield(P1, "Hill Giant");
            let d = t.battlefield(P1, "Wind Drake");
            blocks(t, &[c, other], &[(g, other), (d, c)], &[(g, c)]);
            t.advance_to(P0, Step::EndOfCombat);
            assert_eq!(t.life(P1), 13);
        }),
        // "Level up {3} ... LEVEL 4+ 4/4 Flying, vigilance"
        ("Knight of Cliffhaven", |t, n| {
            for lvl in [3, 4, 5] {
                *t = TestGame::new(2);
                let c = t.battlefield(P0, n);
                assert_eq!(pt(t, c), (2, 2));
                level_up(t, c, lvl, &["Wastes", "Wastes", "Wastes"]);
                assert_eq!(pt(t, c), if lvl >= 4 { (4, 4) } else { (2, 3) });
                let second = t.battlefield(P0, n);
                assert!(pt(t, second) == (2, 2) && !kw(t, second, K::Flying));
                let other = t.battlefield(P0, "Hill Giant");
                let g = t.battlefield(P1, "Hill Giant");
                let d = t.battlefield(P1, "Wind Drake");
                blocks(t, &[c, other], &[(g, other), (d, c)], &[(g, c)]);
                assert_eq!(tapped(t, c), lvl == 3, "vigilance from level 4 on");
                assert!(tapped(t, other));
            }
        }),
        // "Level up {1} ... LEVEL 6-11 6/6 Lifelink"
        ("Transcendent Master", |t, n| {
            let c = t.battlefield(P0, n);
            level_up(t, c, 5, &["Wastes"]);
            assert_eq!(pt(t, c), (3, 3), "level 5: the uppermost box");
            assert!(!kw(t, c, K::Lifelink));
            level_up(t, c, 1, &["Wastes"]);
            assert_eq!(pt(t, c), (6, 6), "LEVEL 6-11");
            let second = t.battlefield(P0, n);
            assert!(pt(t, second) == (3, 3) && !kw(t, second, K::Lifelink));
            t.g.add_counters(obj(second), "level", 12, None);
            assert_eq!((pt(t, c), pt(t, second)), ((6, 6), (9, 9)));
            attack_p1(t, &[c]);
            assert_eq!((t.life(P0), t.life(P1)), (26, 14), "lifelink");
            assert!(!kw(t, c, K::Indestructible));
            t.g.add_counters(obj(c), "level", 5, None);
            assert_eq!(pt(t, c), (6, 6), "level 11");
            assert!(kw(t, c, K::Lifelink) && !kw(t, c, K::Indestructible));
            t.g.add_counters(obj(c), "level", 1, None);
            assert_eq!(pt(t, c), (9, 9), "LEVEL 12+");
            works(t, c, &[K::Lifelink, K::Indestructible]);
            assert_eq!(count_kw(t, c, K::Lifelink), 1, "only the last box's");
        }),
        // "Level up {2}{G} ... LEVEL 4+ 6/6 Trample"
        ("Beastbreaker of Bala Ged", |t, n| {
            let c = t.battlefield(P0, n);
            assert_eq!(pt(t, c), (2, 2));
            level_up(t, c, 3, &["Forest", "Wastes", "Wastes"]);
            assert_eq!(pt(t, c), (4, 4), "LEVEL 1-3");
            assert!(!kw(t, c, K::Trample));
            level_up(t, c, 1, &["Forest", "Wastes", "Wastes"]);
            assert_eq!(pt(t, c), (6, 6), "LEVEL 4+");
            level_up(t, c, 1, &["Forest", "Wastes", "Wastes"]);
            assert_eq!(pt(t, c), (6, 6), "level 5");
            let second = t.battlefield(P0, n);
            assert!(pt(t, second) == (2, 2) && !kw(t, second, K::Trample));
            let b = t.battlefield(P1, "Grizzly Bears");
            t.answer(P0, DecisionKind::Damage, Answer::Numbers(vec![2, 4]));
            t.attack(&[(c, pl(P1))], &[(b, c)]);
            t.resolve_all();
            assert_eq!(t.life(P1), 16, "trample: 2 to the Bears, 4 to P1");
        }),
    ]);
}
