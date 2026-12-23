//! verified-gap-5: static abilities of mixed kinds, part 1: permanents that enter tapped
//! unless a condition holds, station, "all creatures able to block ... do so", artifacts that
//! are creatures under a condition, Auras, a copy effect, a replaced death, and spells that
//! can't be countered or targeted.

#![allow(dead_code)]

use super::structure_activated_2::act;
use super::vg5_common::*;
use super::vg5_other_spells::*;
use mtg_engine::ability::AbilityKind;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::events::MoveCause;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{CardType, Color};
use mtg_engine::*;

/// Whether `id` has an activated ability whose text contains `text`, whatever the case.
pub fn has_act(t: &mut TestGame, id: ObjectId, text: &str) -> bool {
    t.g.recompute();
    let has = |a: &ability::Ability| {
        matches!(a.kind, AbilityKind::Activated(_))
            && a.text.to_lowercase().contains(&text.to_lowercase())
    };
    t.obj_now(id).chars.abilities.iter().any(has)
}

/// In P0's combat `a` attacks P1 along with a Hill Giant while P1, with two untapped Walls and
/// a tapped one, declares no blocks. Returns how many Walls block `a` and how many the Giant.
fn lured(t: &mut TestGame, a: ObjectId) -> (usize, usize) {
    let giant = t.battlefield(P0, "Hill Giant");
    let walls = [0; 3].map(|_| t.battlefield(P1, "Wall of Stone"));
    t.g.tap(walls[2]);
    declare(t, &[(a, pl(P1)), (giant, pl(P1))]);
    block(t, P1, &[]);
    t.advance_to(P0, Step::DeclareBlockers);
    let c = t.g.combat.as_ref().expect("combat");
    assert!(
        c.blocking(walls[2]).is_empty(),
        "a tapped creature isn't able to"
    );
    let n = (c.blockers_of(a).len(), c.blockers_of(giant).len());
    t.advance_to(P0, Step::EndOfCombat);
    assert!(t.life(P1) <= 17, "the Giant wasn't blocked");
    n
}

/// P0 plays `n` (a land from hand) on the board `board`: whether it's untapped, and then
/// whether it alone pays for {G}, {U}, {W}, {B} and {R}.
fn checked_land(n: &str, board: &[(PlayerId, &str)]) -> (bool, [bool; 5]) {
    let mut t = TestGame::new(2);
    for (p, c) in board {
        let l = t.battlefield(*p, c);
        t.g.tap(l);
    }
    // A land card in hand isn't controlled.
    for c in ["Forest", "Island", "Swamp", "Plains", "Mountain"] {
        t.hand(P0, c);
    }
    let l = t.hand(P0, n);
    t.play_land(P0, l).expect("a land drop");
    t.settle();
    assert!(t.on_battlefield(l));
    let pays = [
        "Llanowar Elves",
        "Fugitive Wizard",
        "Savannah Lions",
        "Carnophage",
        "Raging Goblin",
    ]
    .map(|c| {
        let c = t.hand(P0, c);
        !ways(&mut t, P0, c).is_empty()
    });
    (!tapped(&t, l), pays)
}

/// "~ enters tapped unless you control a [a] or a [b]. / {T}: Add [mana of a] or [mana of b]."
/// `dual` is a nonbasic land with the type `a` and a type other than `b`; `others` are the
/// other three basic land types.
fn check_land(n: &str, a: &str, b: &str, dual: &str, others: [&str; 3], pays: [bool; 5]) {
    for one in [a, b, dual] {
        assert_eq!(checked_land(n, &[(P0, one)]), (true, pays), "with {one}");
    }
    let mut no: Vec<_> = others.iter().map(|o| (P0, *o)).collect();
    // Its own kind has no basic land type; the opponent's lands don't count.
    no.extend([(P0, "Wastes"), (P0, n), (P1, a), (P1, b), (P1, dual)]);
    assert_eq!(checked_land(n, &no), (false, [false; 5]), "enters tapped");
}

#[test]
fn vg5_enters_tapped_unless() {
    cr!("614.1d", "614.12", "110.5b");
    cases(&[
        // "This land enters tapped unless you control a Forest or an Island. / {T}: Add {G}
        // or {U}."
        ("Hinterland Harbor", |_, n| {
            let pays = [true, true, false, false, false];
            check_land(
                n,
                "Forest",
                "Island",
                "Bayou",
                ["Plains", "Swamp", "Mountain"],
                pays,
            );
            assert!(checked_land(n, &[(P0, "Tundra")]).0, "a Plains Island");
        }),
        // "This land enters tapped unless you control a Plains or a Swamp. / {T}: Add {W} or
        // {B}."
        ("Isolated Chapel", |_, n| {
            let pays = [false, false, true, true, false];
            check_land(
                n,
                "Plains",
                "Swamp",
                "Tundra",
                ["Forest", "Island", "Mountain"],
                pays,
            );
            assert!(checked_land(n, &[(P0, "Bayou")]).0, "a Swamp Forest");
        }),
        // "This land enters tapped unless you control an Island or a Mountain. / {T}: Add {U}
        // or {R}."
        ("Sulfur Falls", |_, n| {
            let pays = [false, true, false, false, true];
            check_land(
                n,
                "Island",
                "Mountain",
                "Tundra",
                ["Plains", "Swamp", "Forest"],
                pays,
            );
            assert!(checked_land(n, &[(P0, "Taiga")]).0, "a Mountain Forest");
        }),
        // "Flash / This creature enters tapped if it's not your turn."
        ("Eddymurk Crab", |_, n| on_whose_turn(n, (5, 5))),
        // "Flash / This creature enters tapped unless it's your turn."
        ("Horned Loch-Whale // Lagoon Breach", |_, n| {
            on_whose_turn(n, (6, 6))
        }),
    ]);
}

/// P0 casts the creature with flash `n` in each player's turn: it enters tapped in every turn
/// but P0's.
fn on_whose_turn(n: &str, size: (i32, i32)) {
    cr!("702.8a", "102.1");
    for (turn, tap) in [(P0, false), (P1, true), (P2, true)] {
        let mut t = TestGame::new(3);
        t.set_step(turn, Step::PrecombatMain);
        let c = on_stack(&mut t, P0, n, &[]);
        t.resolve_all();
        assert!(t.on_battlefield(c));
        assert_eq!(pt(&mut t, c), size);
        assert_eq!(tapped(&t, c), tap, "in {turn:?}'s turn");
    }
}

/// "12+ | {M}, {T}: Add {M} for each [permanent] you control." `m` is the mana, `basic` the
/// land that pays, `board` puts what P0 and P1 control and returns how many of P0's permanents
/// count, a Darksteel Colossus, which stations it, included.
fn planet(n: &str, m: ManaType, basic: &str, board: fn(&mut TestGame) -> usize) {
    let mut t = TestGame::new(2);
    let planet = t.battlefield(P0, n);
    let eleven = t.battlefield(P0, "Darksteel Colossus");
    let one = t.battlefield(P0, "Raging Goblin");
    let count = board(&mut t);
    let station = |t: &mut TestGame, c: ObjectId| {
        t.answer_choose(P0, &[obj(c)]);
        act(t, P0, planet, "tation", &[]).expect("station");
        assert!(tapped(t, c));
        t.resolve_all();
    };
    station(&mut t, eleven);
    assert_eq!(t.counters(planet, "charge"), 11);
    assert!(!has_act(&mut t, planet, "for each"), "eleven counters");
    station(&mut t, one);
    assert_eq!(t.counters(planet, "charge"), 12);
    assert!(has_act(&mut t, planet, "for each"));
    assert!(!has_act(&mut t, eleven, "for each"), "only the Planet");
    // Its cost: one mana and tapping the Planet.
    assert!(
        act(&mut t, P0, planet, "for each", &[]).is_err(),
        "one mana"
    );
    let land = t.battlefield(P0, basic);
    act(&mut t, P0, planet, "for each", &[]).expect("the station ability");
    assert!(tapped(&t, land) && tapped(&t, planet));
    assert!(t.g.stack.is_empty(), "a mana ability");
    assert_eq!(pool(&t, P0, m), count);
    assert_eq!(t.g.player(P0).mana_pool.total() as usize, count);
    // Eleven counters again: the ability is gone, the others aren't.
    t.g.remove_counters(obj(planet), "charge", 1);
    assert!(!has_act(&mut t, planet, "for each"));
    assert!(has_act(&mut t, planet, "tation"));
}

#[test]
fn vg5_station_mana() {
    cr!("722.2", "722.2a", "702.184a", "605.3b");
    cases(&[
        // "Station / 12+ | {G}, {T}: Add {G} for each creature you control."
        ("Evendo, Waking Haven", |_, n| {
            planet(n, ManaType::G, "Forest", |t| {
                t.battlefield(P0, "Hill Giant");
                t.battlefield(P0, "Memnite");
                t.battlefield(P0, "Bonesplitter");
                t.battlefield(P1, "Hill Giant");
                // The Colossus, the Goblin, the Giant and the Memnite.
                4
            })
        }),
        // "Station / 12+ | {U}, {T}: Add {U} for each artifact you control."
        ("Uthros, Titanic Godcore", |_, n| {
            planet(n, ManaType::U, "Island", |t| {
                t.battlefield(P0, "Hill Giant");
                t.battlefield(P0, "Memnite");
                t.battlefield(P0, "Bonesplitter");
                t.battlefield(P1, "Bonesplitter");
                // The Colossus, the Memnite and the Bonesplitter.
                3
            })
        }),
    ]);
}

#[test]
fn vg5_forced_blocks_and_attacks() {
    cr!("604.2", "611.3a");
    cases(&[
        // "Bestow {5}{G} / All creatures able to block this creature or enchanted creature do
        // so. / Enchanted creature gets +1/+1."
        ("Noble Quarry", |t, n| {
            cr!("509.1c", "702.103b", "702.103f");
            ruling!(
                "Noble Quarry",
                "an Aura with bestow isn't put into its owner's graveyard if it becomes unattached"
            );
            // Bestowed on the Bears: every untapped creature blocks them, none the Giant.
            let bears = t.battlefield(P0, "Grizzly Bears");
            mana(t, P0, "GCCCCC");
            let c = t.hand(P0, n);
            t.cast(P0, c)
                .method(CastMethod::Keyword(KeywordKind::Bestow))
                .target(bears)
                .go();
            t.resolve_all();
            assert!(!is_a(t, c, CardType::Creature));
            assert_eq!(pt(t, bears), (3, 3));
            assert_eq!(lured(t, bears), (2, 0));
            // The Bears die: the Quarry is a 1/1 creature, and does the same for itself.
            kill(t, bears);
            assert!(t.on_battlefield(c) && is_a(t, c, CardType::Creature));
            t.advance_to(P1, Step::Upkeep);
            t.advance_to(P0, Step::PrecombatMain);
            for w in t.named_on_battlefield("Wall of Stone") {
                t.g.move_object(w, Zone::Exile, MoveCause::Effect, None);
            }
            let quarry = t.g.current(c);
            assert_eq!(pt(t, quarry), (1, 1));
            assert_eq!(lured(t, quarry), (2, 0));
            // Without it, nobody has to block.
            let mut t = TestGame::new(2);
            let bears = t.battlefield(P0, "Grizzly Bears");
            let q = on(&mut t, "Pacifism", bears);
            t.g.destroy(q, None);
            assert_eq!(lured(&mut t, bears), (0, 0));
        }),
        // "Threshold — As long as there are seven or more cards in your graveyard, all
        // creatures able to block this creature do so."
        ("Stone-Tongue Basilisk", |_, n| {
            cr!("509.1c");
            for (cards, want) in [(7, (2, 0)), (6, (0, 0))] {
                let mut t = TestGame::new(2);
                for _ in 0..cards {
                    t.graveyard(P0, "Forest");
                }
                for _ in 0..8 {
                    t.graveyard(P1, "Forest");
                }
                let b = t.battlefield(P0, n);
                assert_eq!(lured(&mut t, b), want, "{cards} cards");
            }
        }),
        // "Enchant creature / All creatures attack enchanted creature's controller each combat
        // if able. / When enchanted creature dies, draw a card."
        ("Public Enemy", |t, n| {
            cr!("508.1d", "303.4b", "603.6c");
            *t = TestGame::new(3);
            let enemy = t.battlefield(P1, "Wall of Stone");
            let mine = t.battlefield(P0, "Hill Giant");
            let theirs = t.battlefield(P2, "Craw Wurm");
            let own = t.battlefield(P1, "Hill Giant");
            t.answer_targets(P0, &[obj(enemy)]);
            let aura = pay(t, P0, n);
            t.cast(P0, aura).go();
            t.resolve_all();
            let lives = |t: &TestGame| [P0, P1, P2].map(|p| t.life(p));
            // P0's Giant must attack P1, whether P0 declares an attack on P2 or none.
            t.attack(&[(mine, pl(P2))], &[]);
            assert_eq!(lives(t), [20, 17, 20]);
            // P1's own creatures can't attack P1: they attack nobody.
            t.advance_to(P1, Step::PrecombatMain);
            t.attack(&[], &[]);
            assert!(attack_options(t).iter().any(|o| o.0 == own), "it could");
            assert_eq!(lives(t), [20, 17, 20]);
            // So must P2's, though P2 declares none.
            t.advance_to(P2, Step::PrecombatMain);
            t.attack(&[], &[]);
            assert_eq!(lives(t), [20, 11, 20]);
            // The enchanted creature dies: P0 draws a card, and nobody has to attack.
            let hands = [P0, P1, P2].map(|p| t.hand_size(p));
            kill(t, enemy);
            assert!(t.in_graveyard(P0, n));
            assert_eq!(
                [P0, P1, P2].map(|p| t.hand_size(p)),
                [hands[0] + 1, hands[1], hands[2]]
            );
            t.advance_to(P0, Step::PrecombatMain);
            t.attack(&[], &[]);
            assert!(attack_options(t).iter().any(|o| o.0 == mine));
            t.advance_to(P2, Step::PrecombatMain);
            t.attack(&[(theirs, pl(P0))], &[]);
            assert_eq!(lives(t), [14, 11, 20]);
        }),
        // "Enchant creature / Enchanted creature can block any number of creatures."
        ("Entangler", |_, n| {
            cr!("509.1a", "509.1b", "303.4b");
            // P1's Wall, enchanted or not, is declared as blocking three attackers: the damage
            // dealt to it and P1's life; and how many of them it could be declared to block.
            let go = |enchanted: bool| {
                let mut t = TestGame::new(2);
                let wall = t.battlefield(P1, "Wall of Stone");
                let other = t.battlefield(P1, "Wall of Stone");
                on(&mut t, n, if enchanted { wall } else { other });
                let a = [0; 3].map(|_| t.battlefield(P0, "Raging Goblin"));
                declare(&mut t, &a.map(|x| (x, pl(P1))));
                block(&mut t, P1, &a.map(|x| (wall, x)));
                t.advance_to(P0, Step::DeclareAttackers);
                let opts = [wall, other].map(|w| (w, a.to_vec()));
                let legal = [0, 1, 2, 3].map(|k| {
                    let d: Vec<_> = a[..k].iter().map(|x| (wall, *x)).collect();
                    mtg_engine::combat::block_declaration_legal(&t.g, &opts, &d)
                });
                t.advance_to(P0, Step::EndOfCombat);
                assert_eq!(block_options(&t), opts);
                (legal, damage(&t, wall), t.life(P1))
            };
            assert_eq!(
                go(true),
                ([true; 4], 3, 20),
                "any number: none to all three"
            );
            let (legal, dealt, _) = go(false);
            assert_eq!(legal, [true, true, false, false], "one creature at most");
            assert!(dealt <= 1, "the declaration of three blocks isn't made");
        }),
    ]);
}

#[test]
fn vg5_artifacts_that_are_creatures() {
    cr!("301.7", "301.7a", "301.7b", "611.3a");
    cases(&[
        // "As long as you control eight or more permanents named Phoenix Fleet Airship, this
        // Vehicle is an artifact creature."
        ("Phoenix Fleet Airship", |t, n| {
            let ships = t.lands(P0, n, 7);
            // Other Vehicles of P0's and an opponent's Airships don't count.
            let mangler = t.battlefield(P0, "Midnight Mangler");
            let theirs = t.lands(P1, n, 3);
            assert!(
                ships.iter().all(|s| !is_a(t, *s, CardType::Creature)),
                "seven"
            );
            let eighth = t.battlefield(P0, n);
            for s in ships.iter().chain([&eighth]) {
                assert!(is_a(t, *s, CardType::Creature) && is_a(t, *s, CardType::Artifact));
                assert!(t.obj_now(*s).chars.has_subtype("Vehicle"));
                assert_eq!(pt(t, *s), (4, 4));
            }
            assert!(
                theirs.iter().all(|s| !is_a(t, *s, CardType::Creature)),
                "P1's three"
            );
            assert!(!is_a(t, mangler, CardType::Creature), "not an Airship");
            attack_p1(t, &[eighth]);
            assert_eq!(t.life(P1), 16);
            t.g.move_object(eighth, Zone::Exile, MoveCause::Effect, None);
            assert!(
                ships.iter().all(|s| !is_a(t, *s, CardType::Creature)),
                "seven again"
            );
        }),
        // "During turns other than yours, this Vehicle is an artifact creature. / Crew 2"
        ("Midnight Mangler", |t, n| {
            cr!("102.1", "702.122a");
            *t = TestGame::new(3);
            let m = t.battlefield(P0, n);
            let copter = t.battlefield(P0, "Smuggler's Copter");
            let giant = t.battlefield(P0, "Hill Giant");
            t.battlefield(P0, "Wall of Stone");
            assert!(!is_a(t, m, CardType::Creature), "P0's turn");
            for (turn, step) in [(P1, Step::Upkeep), (P2, Step::Upkeep)] {
                t.advance_to(turn, step);
                assert!(is_a(t, m, CardType::Creature) && is_a(t, m, CardType::Artifact));
                assert!(!is_a(t, copter, CardType::Creature), "only this Vehicle");
                assert_eq!(pt(t, m), (3, 3));
            }
            // It blocks.
            let goblin = t.battlefield(P2, "Raging Goblin");
            t.attack(&[(goblin, pl(P0))], &[(m, goblin)]);
            t.resolve_all();
            assert!(!t.on_battlefield(goblin));
            assert_eq!((t.life(P0), damage(t, m)), (20, 1));
            // P0's next turn: not a creature until it's crewed.
            t.advance_to(P0, Step::PrecombatMain);
            assert!(!is_a(t, m, CardType::Creature) && is_a(t, m, CardType::Artifact));
            t.answer_choose(P0, &[obj(giant)]);
            act(t, P0, m, "Crew", &[]).expect("crew 2");
            t.resolve_all();
            assert!(tapped(t, giant) && is_a(t, m, CardType::Creature));
        }),
    ]);
}

#[test]
fn vg5_auras_with_a_graveyard_condition() {
    cr!("207.2c", "303.4b", "303.4e", "613.4c", "611.3a");
    cases(&[
        // "Enchanted creature gets +1/+1. / Delirium — Enchanted creature gets an additional
        // +2/+2 as long as there are four or more card types among cards in your graveyard."
        ("Strange Augmentation", |t, n| {
            cr!("205.2a");
            // "Your": P0 controls the Aura, P1 the creature.
            let bears = t.battlefield(P1, "Grizzly Bears");
            let other = t.battlefield(P1, "Grizzly Bears");
            for c in [
                "Forest",
                "Shock",
                "Divination",
                "Glorious Anthem",
                "Memnite",
            ] {
                t.graveyard(P1, c);
            }
            let aura = on(t, n, bears);
            assert_eq!(pt(t, bears), (3, 3), "none in P0's graveyard");
            // Four cards with three types: artifact and creature, instant.
            for c in ["Memnite", "Shock", "Opt", "Hill Giant"] {
                t.graveyard(P0, c);
            }
            assert_eq!(pt(t, bears), (3, 3), "three types");
            let land = t.graveyard(P0, "Forest");
            assert_eq!(pt(t, bears), (5, 5), "four types");
            assert_eq!(pt(t, other), (2, 2));
            t.graveyard(P0, "Divination");
            assert_eq!(pt(t, bears), (5, 5), "no more for five");
            for name in ["Forest", "Divination"] {
                let c = t.g.find_in_zone(Zone::Graveyard(P0), name)[0];
                t.g.move_object(c, Zone::Exile, MoveCause::Effect, None);
            }
            assert_eq!(t.zone(land), Zone::Exile);
            assert_eq!(pt(t, bears), (3, 3), "three again");
            t.g.move_object(aura, Zone::Exile, MoveCause::Effect, None);
            assert_eq!(pt(t, bears), (2, 2));
        }),
        // "Enchanted creature gets +2/-2. / Threshold — Enchanted creature gets an additional
        // +2/-2 as long as there are seven or more cards in your graveyard."
        ("Patriarch's Desire", |t, n| {
            let beast = t.battlefield(P1, "Siege Mastodon");
            let other = t.battlefield(P1, "Siege Mastodon");
            for _ in 0..7 {
                t.graveyard(P1, "Forest");
            }
            let aura = on(t, n, beast);
            for _ in 0..6 {
                t.graveyard(P0, "Forest");
            }
            assert_eq!(pt(t, beast), (5, 3), "six cards of P0's");
            let seventh = t.graveyard(P0, "Forest");
            assert_eq!(pt(t, beast), (7, 1), "seven");
            t.graveyard(P0, "Forest");
            assert_eq!(pt(t, beast), (7, 1), "eight");
            assert_eq!(pt(t, other), (3, 5));
            for c in [seventh, top_of_graveyard(t)] {
                t.g.move_object(c, Zone::Exile, MoveCause::Effect, None);
            }
            assert_eq!(pt(t, beast), (5, 3), "six again");
            t.g.move_object(aura, Zone::Exile, MoveCause::Effect, None);
            assert_eq!(pt(t, beast), (3, 5));
        }),
    ]);
}

/// The card put into P0's graveyard last.
fn top_of_graveyard(t: &TestGame) -> ObjectId {
    *gy(t, P0).last().expect("a card")
}

#[test]
fn vg5_metamorphic_alteration() {
    cr!("707.2", "707.2c", "614.12a", "613.1a");
    cases(&[
        // "Enchant creature / As this Aura enters, choose a creature. / Enchanted creature is a
        // copy of the chosen creature."
        ("Metamorphic Alteration", |t, n| {
            ruling!(
                "Metamorphic Alteration",
                "You can choose only a creature on the battlefield."
            );
            ruling!(
                "Metamorphic Alteration",
                "It doesn't copy whether that creature is tapped or untapped, whether it has any counters on it"
            );
            ruling!(
                "Metamorphic Alteration",
                "or if that creature leaves the battlefield, the enchanted creature's characteristics are unaffected"
            );
            let bears = t.battlefield(P0, "Grizzly Bears");
            let angel = t.battlefield(P1, "Serra Angel");
            let axe = t.battlefield(P1, "Bonesplitter");
            let dead = t.graveyard(P1, "Hill Giant");
            t.g.add_counters(obj(angel), "+1/+1", 1, None);
            t.g.tap(angel);
            let c = pay(t, P0, n);
            t.answer_choose(P0, &[obj(angel)]);
            t.cast(P0, c).target(bears).go();
            offers(t, &[obj(bears), obj(angel)], &[obj(axe)]);
            t.resolve_all();
            let mut o = last_offered(t);
            o.sort();
            assert_eq!(o, [obj(bears), obj(angel)], "not {dead:?}, a card");
            assert_eq!(choice_range(t), (1, 1), "a creature");
            let is_angel = |t: &mut TestGame| {
                assert_eq!(pt(t, bears), (4, 4), "without the counter");
                works(t, bears, &[KeywordKind::Flying, KeywordKind::Vigilance]);
                assert_eq!(colors(t, bears), [Color::White]);
                let o = t.obj_now(bears);
                assert_eq!(o.chars.name, "Serra Angel");
                assert!(o.chars.has_subtype("Angel") && !o.chars.has_subtype("Bear"));
                assert!(!o.tapped && o.controller == P0);
            };
            is_angel(t);
            assert_eq!(pt(t, angel), (5, 5));
            kill(t, angel);
            is_angel(t);
            let aura = t.g.current(c);
            t.g.move_object(aura, Zone::Exile, MoveCause::Effect, None);
            assert_eq!(pt(t, bears), (2, 2));
            assert_eq!(t.obj_now(bears).chars.name, "Grizzly Bears");
        }),
        // A creature copied from: a token, one with an ability that triggers as it dies, and an
        // animated land.
        ("Metamorphic Alteration", |t, n| {
            ruling!(
                "Metamorphic Alteration",
                "The enchanted creature doesn't become a token in this case."
            );
            ruling!(
                "Metamorphic Alteration",
                "so any \"when this creature dies\" abilities it gains from the copy effect will trigger"
            );
            ruling!(
                "Metamorphic Alteration",
                "This causes Metamorphic Alteration to be illegally attached, and it's put into its owner's graveyard."
            );
            cr!("704.5m");
            // P0's `on` enchanted with the Alteration, which copies `from`.
            let enchant = |t: &mut TestGame, on: ObjectId, from: ObjectId| {
                let c = pay(t, P0, n);
                t.answer_choose(P0, &[obj(from)]);
                t.cast(P0, c).target(on).go();
                t.resolve_all();
                c
            };
            cast_resolve(t, P1, "Raise the Alarm", &[]);
            let token = all_tokens(t, P1)[0];
            let bears = t.battlefield(P0, "Grizzly Bears");
            enchant(t, bears, token);
            assert_eq!(pt(t, bears), (1, 1));
            assert_eq!(colors(t, bears), [Color::White]);
            assert!(t.obj_now(bears).chars.has_subtype("Soldier"));
            assert!(!t.obj_now(bears).is_token());
            t.g.move_object(bears, Zone::Hand(P0), MoveCause::Effect, None);
            t.settle();
            assert_eq!(t.zone(bears), Zone::Hand(P0), "it's still a card");
            let traveler = t.battlefield(P1, "Doomed Traveler");
            let bears = t.battlefield(P0, "Grizzly Bears");
            enchant(t, bears, traveler);
            kill(t, bears);
            assert_eq!(tokens(t, P0, "Spirit").len(), 1);
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
            let village = t.battlefield(P1, "Treetop Village");
            mana(t, P1, "GC");
            act(t, P1, village, "3/3 green Ape", &[]).expect("animate");
            t.resolve_all();
            assert!(is_a(t, village, CardType::Creature));
            let bears = t.battlefield(P0, "Grizzly Bears");
            let aura = enchant(t, bears, village);
            assert_eq!(t.zone(aura), Zone::Graveyard(P0));
            assert!(is_a(t, bears, CardType::Creature) && !is_a(t, bears, CardType::Land));
            assert_eq!(t.obj_now(bears).chars.name, "Grizzly Bears");
        }),
    ]);
}

#[test]
fn vg5_replaced_death() {
    cr!("614.6", "700.4", "614.1a");
    cases(&[
        // "If this creature would die, put it on the bottom of its owner's library instead."
        ("Nissa's Chosen", |t, n| {
            t.battlefield(P0, "Grim Haruspex");
            let a = t.battlefield(P0, n);
            let theirs = t.battlefield(P0, n);
            let bears = t.battlefield(P0, "Grizzly Bears");
            owned_by(t, theirs, P1);
            let below = |t: &TestGame, p: PlayerId| t.g.player(p).library[0];
            // Destroyed, and put into the graveyard with toughness 0: neither dies.
            kill(t, a);
            assert_eq!(below(t, P0), t.g.current(a), "the bottom of P0's library");
            t.g.add_counters(obj(theirs), "-1/-1", 3, None);
            t.resolve_all();
            assert_eq!(below(t, P1), t.g.current(theirs), "its owner's library");
            assert!(!t.in_graveyard(P0, n) && !t.in_graveyard(P1, n));
            assert_eq!(
                t.hand_size(P0),
                0,
                "nothing died: Grim Haruspex drew nothing"
            );
            kill(t, bears);
            assert!(t.in_graveyard(P0, "Grizzly Bears"));
            assert_eq!(t.hand_size(P0), 1, "a creature that does die");
            // Sacrificed, too.
            let c = t.battlefield(P0, n);
            t.g.sacrifice(c, P0);
            t.resolve_all();
            assert_eq!(below(t, P0), t.g.current(c));
            assert_eq!(t.hand_size(P0), 1);
            // Leaving otherwise isn't dying, nor is being discarded.
            for z in [Zone::Hand(P0), Zone::Exile] {
                let c = t.battlefield(P0, n);
                t.g.move_object(c, z, MoveCause::Effect, None);
                t.resolve_all();
                assert_eq!(t.zone(c), z);
            }
            let c = t.hand(P0, n);
            t.g.move_object(c, Zone::Graveyard(P0), MoveCause::Discard, None);
            assert_eq!(t.zone(c), Zone::Graveyard(P0));
        }),
    ]);
}

#[test]
fn vg5_uncounterable_and_untargetable() {
    cr!("101.2");
    cases(&[
        // "As an additional cost to cast this spell, you may reveal a Dragon card from your
        // hand. / If you revealed a Dragon card or controlled a Dragon as you cast this spell,
        // this spell can't be countered. / Draw four cards."
        ("Dragonlord's Prerogative", |_, n| {
            cr!("601.2b", "601.2i", "701.6a", "121.1");
            ruling!(
                "Dragonlord's Prerogative",
                "you must control a Dragon as you are finished casting the spell to get the bonus"
            );
            // Dragons in the places named (by zone and player) as it's cast, revealed if
            // `reveal`; then `after`; whether a Counterspell counters it.
            let go = |places: &[&str], reveal: bool, after: fn(&mut TestGame, Option<ObjectId>)| {
                let mut t = TestGame::new(2);
                let mut mine = None;
                for p in places {
                    let d = "Shivan Dragon";
                    match *p {
                        "hand" => mine = Some(t.hand(P0, d)),
                        "battlefield" => mine = Some(t.battlefield(P0, d)),
                        _ => {
                            t.battlefield(P1, d);
                            t.hand(P1, d);
                            t.graveyard(P0, d);
                            t.hand(P0, "Grizzly Bears");
                        }
                    }
                }
                t.answer(P0, DecisionKind::OptionalCost, Answer::Bool(reveal));
                let s = on_stack(&mut t, P0, n, &[]);
                let costs = asked_of(&t, P0, |d| matches!(d, Decision::OptionalCost { .. }));
                assert_eq!(
                    costs,
                    places.contains(&"hand") as usize,
                    "a Dragon card to reveal"
                );
                if places.contains(&"hand") {
                    assert_eq!(mtg_engine::reveal::is_revealed(&t.g, mine.unwrap()), reveal);
                    assert_eq!(t.zone(mine.unwrap()), Zone::Hand(P0));
                }
                after(&mut t, mine);
                let hand = t.hand_size(P0);
                on_stack(&mut t, P1, "Counterspell", &[obj(s)]);
                t.resolve_all();
                let c = countered(&t, s);
                assert_eq!(t.hand_size(P0) - hand, if c { 0 } else { 4 });
                c
            };
            assert!(go(&[], false, |_, _| {}), "no Dragon");
            assert!(go(&["elsewhere"], false, |_, _| {}), "none of P0's to use");
            assert!(!go(&["hand"], true, |_, _| {}), "revealed");
            assert!(go(&["hand"], false, |_, _| {}), "not revealed");
            assert!(!go(&["battlefield"], false, |_, _| {}), "controlled");
            // As it was cast: a Dragon gone since still counts, one that came since doesn't.
            let dies = |t: &mut TestGame, d: Option<ObjectId>| {
                t.g.destroy(d.unwrap(), None);
                t.settle();
                assert!(!t.on_battlefield(d.unwrap()));
            };
            assert!(!go(&["battlefield"], false, dies));
            assert!(go(&[], false, |t, _| {
                t.battlefield(P0, "Shivan Dragon");
            }));
        }),
        // "This creature can't be the target of spells unless it attacked or blocked this
        // turn."
        ("Lurker", |t, n| {
            cr!("115.1", "506.4");
            let lurker = t.battlefield(P0, n);
            let other = t.battlefield(P0, n);
            let giant = t.battlefield(P1, "Hill Giant");
            // Whether each player's spells can target the first Lurker and the second.
            let can = |t: &mut TestGame| {
                [P0, P1].map(|p| {
                    let s = on_stack(t, p, "Shock", &[pl(P1)]);
                    t.g.move_object(s, Zone::Exile, MoveCause::Effect, None);
                    let c = target_choices(t, p).pop().unwrap();
                    assert!(c.contains(&obj(giant)));
                    (c.contains(&obj(lurker)), c.contains(&obj(other)))
                })
            };
            assert_eq!(can(t), [(false, false); 2]);
            // Abilities can target it.
            let pinger = t.battlefield(P0, "Prodigal Sorcerer");
            act(t, P0, pinger, "1 damage", &[pl(P1)]).unwrap();
            offers(t, &[obj(lurker), obj(other)], &[]);
            t.resolve_all();
            // It attacks: for the rest of that turn.
            declared(t, &[lurker]);
            assert_eq!(can(t), [(true, false); 2], "attacking");
            t.advance_to(P0, Step::PostcombatMain);
            assert_eq!(can(t), [(true, false); 2], "it attacked this turn");
            t.advance_to(P1, Step::PrecombatMain);
            assert_eq!(can(t), [(false, false); 2], "last turn");
            // The other one blocks.
            let goblin = t.battlefield(P1, "Raging Goblin");
            t.attack(&[(goblin, pl(P0))], &[(other, goblin)]);
            t.settle();
            assert_eq!(damage(t, other), 1, "it blocked");
            assert_eq!(can(t), [(false, true); 2]);
            t.advance_to(P0, Step::PrecombatMain);
            assert_eq!(can(t), [(false, false); 2], "last turn");
        }),
    ]);
}
