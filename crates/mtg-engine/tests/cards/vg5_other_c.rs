//! verified-gap-5: the rest of chunk 5's list c: mana with a spending restriction, mana of
//! the types Gates could produce, text and target changes, amassing, animated lands, and
//! modal counterspells.

#![allow(dead_code)]

use super::structure_activated_2::act;
use super::vg5_common::*;
use super::vg5_exile::*;
use super::vg5_exile_2::lives;
use mtg_engine::card::card;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::dungeons;
use mtg_engine::keywords::KeywordKind;
use mtg_engine::mana::ManaType;
use mtg_engine::object::{CastMethod, Zone};
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::{CardType, Color};
use mtg_engine::*;

/// The words Crystal Spray can replace, as the engine lists them.
const WORDS: [&str; 10] = [
    "white", "blue", "black", "red", "green", "Plains", "Island", "Swamp", "Mountain", "Forest",
];

/// The words that can replace `from`: the others of its kind.
fn others(from: &str) -> Vec<&'static str> {
    let i = WORDS.iter().position(|w| *w == from).expect("a word");
    let kind = if i < 5 { &WORDS[..5] } else { &WORDS[5..] };
    kind.iter().copied().filter(|w| *w != from).collect()
}

/// P0 casts Crystal Spray on `target`, replacing `from` with `to`, and it resolves.
fn spray(t: &mut TestGame, target: ObjectId, from: &str, to: &str) {
    let i = |v: &[&str], w: &str| Answer::Index(v.iter().position(|x| *x == w).expect("a word"));
    casts(t, P0, "Crystal Spray", &[obj(target)]);
    let from_n = t.asked().len();
    let hand = t.hand_size(P0);
    t.answer(P0, DecisionKind::Option, i(&WORDS, from));
    t.answer(P0, DecisionKind::Option, i(&others(from), to));
    t.resolve();
    let asked: Vec<Vec<String>> = t.asked()[from_n..]
        .iter()
        .filter_map(|(p, d)| match d {
            Decision::ChooseOption { options, .. } if *p == P0 => Some(options.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(asked.len(), 2, "chosen on resolution");
    assert_eq!(asked[0], WORDS);
    assert_eq!(asked[1], others(from), "another word of the same kind");
    assert_eq!(t.hand_size(P0), hand + 1, "draw a card");
}

/// The mana of type `m` in P0's pool.
fn pool(t: &TestGame, m: ManaType) -> u32 {
    t.g.player(P0).mana_pool.count(m) as u32
}

#[test]
fn vg5_mana_structures() {
    cr!("106.1b", "605.1a");
    cases(&[
        ("The Mightstone and Weakstone", |t, n| {
            // "{T}: Add {C}{C}. This mana can't be spent to cast nonartifact spells."
            cr!("106.6");
            let stone = t.battlefield(P0, n);
            // {1}{C} instant and {2} artifact.
            let instant = t.hand(P0, "Spatial Contortion");
            let giant = t.battlefield(P1, "Hill Giant");
            act(t, P0, stone, "Add {C}{C}", &[]).unwrap();
            assert_eq!(pool(t, ManaType::C), 2);
            assert!(tapped(t, stone));
            assert_eq!(t.stack_len(), 0);
            assert!(t.cast(P0, instant).target(giant).try_go().is_err());
            t.clear_answers();
            assert_eq!(pool(t, ManaType::C), 2, "not spent");
            let sable = t.hand(P0, "Bronze Sable");
            t.cast(P0, sable).go();
            assert_eq!(pool(t, ManaType::C), 0);
            t.resolve_all();
            assert!(t.on_battlefield(sable));
            // It can be spent on abilities: equip {1} and a nonartifact's {2}.
            t.g.untap(stone);
            let axe = t.battlefield(P0, "Bonesplitter");
            act(t, P0, stone, "Add {C}{C}", &[]).unwrap();
            act(t, P0, axe, "equip", &[obj(sable)]).unwrap();
            assert_eq!(pool(t, ManaType::C), 1);
            t.resolve_all();
            assert_eq!(pt(t, sable), (4, 1));
            // The same instant with other mana.
            mana(t, P0, "CC");
            t.g.tap(stone);
            t.cast(P0, instant).target(giant).go();
        }),
        ("Plaza of Harmony", |t, n| {
            // "{T}: Add one mana of any type that a Gate you control could produce."
            cr!("106.7");
            ruling!(
                "Plaza of Harmony",
                "it doesn’t check whether a Gate is untapped"
            );
            ruling!(
                "Plaza of Harmony",
                "The types of mana are white, blue, black, red, green, and colorless"
            );
            let plaza = t.battlefield(P0, n);
            t.battlefield(P0, "Forest");
            t.battlefield(P1, "Rakdos Guildgate");
            // No Gate of P0's: no mana.
            act(t, P0, plaza, "Gate you control", &[]).unwrap();
            assert!(tapped(t, plaza));
            assert_eq!(t.g.player(P0).mana_pool.total(), 0);
            t.g.untap(plaza);
            let gate = t.battlefield(P0, "Azorius Guildgate");
            t.g.tap(gate);
            t.answer(P0, DecisionKind::Option, Answer::Index(1));
            act(t, P0, plaza, "Gate you control", &[]).unwrap();
            assert_eq!(
                last_options(t).len(),
                2,
                "{{W}} or {{U}}: {:?}",
                last_options(t)
            );
            assert_eq!(pool(t, ManaType::U), 1);
            assert_eq!(t.g.player(P0).mana_pool.total(), 1);
            assert_eq!(t.stack_len(), 0, "a mana ability");
            // Any type: {C} too.
            let mut t = TestGame::new(2);
            let plaza = t.battlefield(P0, n);
            t.battlefield(P0, "Basilisk Gate");
            act(&mut t, P0, plaza, "Gate you control", &[]).unwrap();
            assert_eq!(pool(&t, ManaType::C), 1);
        }),
        ("Desolation of Smaug", |t, n| {
            // "Desolation of Smaug deals 3 damage to each non-Dragon creature. Add four mana in
            // any combination of colors. Spend this mana only to cast Dragon spells."
            cr!("106.6", "120.3e");
            let maw = t.battlefield(P1, "Colossal Dreadmaw");
            let mine = t.battlefield(P0, "Hill Giant");
            let whelp = t.battlefield(P1, "Dragon Hatchling");
            // Neither of these is a creature.
            let jace = t.battlefield(P1, "Jace Beleren");
            let train = t.battlefield(P1, "Aradara Express");
            for i in [3, 3, 1, 4] {
                t.answer(P0, DecisionKind::Option, Answer::Index(i));
            }
            cast_resolve(t, P0, n, &[]);
            assert_eq!(damage(t, maw), 3);
            assert!(!t.on_battlefield(mine));
            assert!(t.on_battlefield(whelp) && damage(t, whelp) == 0);
            assert_eq!((t.counters(jace, "loyalty"), damage(t, train)), (3, 0));
            let got = [ManaType::R, ManaType::U, ManaType::G].map(|m| pool(t, m));
            assert_eq!(got, [2, 1, 1], "two red, one blue, one green");
            assert_eq!(t.g.player(P0).mana_pool.total(), 4);
            // Not on another creature spell or on an ability.
            let goblin = t.hand(P0, "Raging Goblin");
            assert!(t.cast(P0, goblin).try_go().is_err());
            let whelp = t.battlefield(P0, "Dragon Hatchling");
            assert!(act(t, P0, whelp, "+1/+0", &[]).is_err());
            assert_eq!(t.g.player(P0).mana_pool.total(), 4);
            // {4}{R}{R} with two lands.
            mana(t, P0, "CC");
            let shivan = t.hand(P0, "Shivan Dragon");
            t.cast(P0, shivan).go();
            assert_eq!(t.g.player(P0).mana_pool.total(), 0);
            t.resolve_all();
            assert!(t.on_battlefield(shivan));
        }),
        ("Rosethorn Acolyte // Seasonal Ritual", |t, n| {
            // Seasonal Ritual: "Add one mana of any color."
            cr!("716.3d", "716.3");
            ruling!(
                "Rosethorn Acolyte // Seasonal Ritual",
                "For as long as it remains exiled, that player may cast it as a permanent spell"
            );
            for (i, m) in ManaType::ALL[..5].iter().copied().enumerate() {
                let mut t = TestGame::new(2);
                let c = t.hand(P0, n);
                mana(&mut t, P0, "G");
                t.answer(P0, DecisionKind::Option, Answer::Index(i));
                t.cast(P0, c).method(CastMethod::Half(1)).go();
                assert_eq!(t.g.player(P0).mana_pool.total(), 0);
                t.resolve_all();
                assert_eq!(last_options(&t).len(), 5);
                assert_eq!(pool(&t, m), 1);
                assert_eq!(t.g.player(P0).mana_pool.total(), 1);
                assert!(exiled(&t, c));
            }
            let c = t.hand(P0, n);
            mana(t, P0, "G");
            t.cast(P0, c).method(CastMethod::Half(1)).go();
            t.resolve_all();
            t.advance_to(P0, Step::PostcombatMain);
            let c = t.g.current(c);
            mana(t, P0, "GCC");
            mana(t, P1, "GCC");
            assert_eq!(ways(t, P1, c), vec![], "its controller only");
            assert_eq!(ways(t, P0, c).len(), 1, "the creature, not the Adventure");
            let w = ways(t, P0, c)[0].clone();
            t.cast(P0, c).method(w).go();
            assert_eq!(t.g.max_mana_available(P0), 0, "for {{2}}{{G}}");
            t.resolve_all();
            assert_eq!(count_named(t, P0, "Rosethorn Acolyte"), 1);
        }),
    ]);
}

#[test]
fn vg5_changing_lands_words_targets_and_armies() {
    cr!("608.2c");
    cases(&[
        ("Natural Affinity", |t, n| {
            // "All lands become 2/2 creatures until end of turn. They're still lands."
            cr!("611.2c", "611.2a", "205.1b", "302.6");
            ruling!(
                "Natural Affinity",
                "It doesn’t matter how long the permanent has been a creature"
            );
            let mine = t.battlefield(P0, "Forest");
            let theirs = t.battlefield(P1, "Azorius Guildgate");
            let fresh = t.battlefield_sick(P0, "Forest");
            let axe = t.battlefield(P0, "Bonesplitter");
            cast_resolve(t, P0, n, &[]);
            let late = t.battlefield(P1, "Forest");
            for l in [mine, theirs, fresh] {
                assert_eq!(pt(t, l), (2, 2));
                assert!(is_a(t, l, CardType::Creature) && is_a(t, l, CardType::Land));
            }
            assert!(t.obj_now(mine).chars.has_subtype("Forest"));
            assert!(!is_a(t, late, CardType::Creature), "it came later");
            assert!(!is_a(t, axe, CardType::Creature));
            assert!(t.activate(P0, fresh, 0, &[]).is_err(), "summoning sick");
            t.g.untap(mine);
            t.activate(P0, mine, 0, &[]).expect("{T}: Add {G}");
            after_turn(t);
            for l in [mine, theirs, fresh] {
                assert!(t.on_battlefield(l) && !is_a(t, l, CardType::Creature));
            }
        }),
        ("Tidings of War", |t, n| {
            // "Amass Goblins 1. If this spell was cast from a graveyard, amass Goblins 3
            // instead." "Flashback {3}{R}"
            cr!("701.47a", "702.34a", "614.15");
            ruling!(
                "Tidings of War",
                "A spell cast using flashback will always be exiled afterward"
            );
            ruling!(
                "Tidings of War",
                "If that Army isn't already a Goblin, it becomes a Goblin in addition to its other types"
            );
            let c = cast_resolve(t, P0, n, &[]);
            let army = assert_tokens(
                t,
                P0,
                1,
                "Goblin",
                Some((1, 1)),
                &[Color::Black],
                CardType::Creature,
            )[0];
            assert!(t.obj_now(army).chars.has_subtype("Army"));
            assert_eq!(t.counters(army, "+1/+1"), 1);
            let c = t.g.current(c);
            mana(t, P0, "RCCC");
            let flashback = CastMethod::Keyword(KeywordKind::Flashback);
            t.cast(P0, c).method(flashback).go();
            t.resolve_all();
            assert_eq!(all_tokens(t, P0), vec![army], "the Army it had");
            assert_eq!(t.counters(army, "+1/+1"), 4, "three, not one and three");
            assert!(exiled(t, c));
            // A Zombie Army becomes a Goblin too.
            let mut t = TestGame::new(2);
            cast_resolve(&mut t, P0, "Relentless Advance", &[]);
            let army = tokens(&t, P0, "Zombie")[0];
            assert!(!t.obj_now(army).chars.has_subtype("Goblin"));
            cast_resolve(&mut t, P0, n, &[]);
            assert_eq!(all_tokens(&t, P0), vec![army]);
            assert_eq!(pt(&mut t, army), (4, 4));
            after_turn(&mut t);
            for s in ["Goblin", "Zombie", "Army"] {
                assert!(t.obj_now(army).chars.has_subtype(s), "{s}");
            }
        }),
        ("Reroute", |t, n| {
            // "Change the target of target activated ability with a single target. Draw a
            // card."
            cr!("115.7", "115.7a");
            ruling!("Reroute", "Activated abilities contain a colon");
            let pinger = t.battlefield(P1, "Prodigal Sorcerer");
            let wall = t.battlefield(P1, "Wall of Stone");
            let mine = t.battlefield(P0, "Hill Giant");
            let ping = act(t, P1, pinger, "damage", &[obj(mine)]).unwrap().unwrap();
            // An ability with two targets, a triggered one with one, a spell with one and an
            // activated one with none.
            let guild = t.battlefield(P0, "Combine Guildmage");
            let two = [t.battlefield(P0, "Hill Giant"), mine];
            t.g.add_counters(obj(two[0]), "+1/+1", 1, None);
            mana(t, P0, "UC");
            let moves = act(t, P0, guild, "Move", &two.map(obj)).unwrap().unwrap();
            let shock = casts(t, P1, "Shock", &[pl(P0)]);
            let kavu = t.enter(P1, "Flametongue Kavu");
            t.answer_targets(P1, &[obj(wall)]);
            t.settle();
            let trigger = *t.g.stack.last().unwrap();
            assert_eq!(t.stack_len(), 4, "{kavu:?}'s ability");
            let loot = t.battlefield(P0, "Merfolk Looter");
            let none = act(t, P0, loot, "draw", &[]).unwrap().unwrap();
            let hand = t.hand_size(P0);
            let c = pay(t, P0, n);
            t.answer_targets(P0, &[obj(ping)]);
            t.answer_targets(P0, &[obj(wall)]);
            t.cast(P0, c).go();
            offers(
                t,
                &[obj(ping)],
                &[obj(moves), obj(shock), obj(trigger), obj(none)],
            );
            t.resolve();
            assert_eq!(t.hand_size(P0), hand + 1, "draw a card");
            let si = t.obj_now(ping).stack.as_ref().unwrap();
            assert_eq!(si.chosen[0].targets, vec![vec![obj(wall)]]);
            t.resolve_all();
            assert_eq!(damage(t, wall), 1 + 4, "with Flametongue Kavu's 4");
            assert_eq!(damage(t, mine), 0);
            // Equip: "target creature you control", you being the ability's controller. With
            // no other legal target, it's unchanged, and P0 still draws a card.
            let mut t = TestGame::new(2);
            let axe = t.battlefield(P1, "Bonesplitter");
            t.set_step(P1, Step::PrecombatMain);
            let a = t.battlefield(P1, "Hill Giant");
            t.battlefield(P0, "Hill Giant");
            mana(&mut t, P1, "CC");
            let eq = act(&mut t, P1, axe, "equip", &[obj(a)]).unwrap().unwrap();
            casts(&mut t, P0, n, &[obj(eq)]);
            t.resolve_all();
            assert_eq!(t.obj_now(axe).attached_to, Some(obj(a)));
            assert_eq!(t.hand_size(P0), 1);
            // With another, it's changed (even to the only one).
            let b = t.battlefield(P1, "Trained Armodon");
            let eq = act(&mut t, P1, axe, "equip", &[obj(a)]).unwrap().unwrap();
            casts(&mut t, P0, n, &[obj(eq)]);
            t.resolve_all();
            assert_eq!(t.obj_now(axe).attached_to, Some(obj(b)));
        }),
        ("Crystal Spray", |t, _| {
            // "Change the text of target spell or permanent by replacing all instances of one
            // color word with another or one basic land type with another until end of turn.
            // Draw a card."
            cr!("612.1", "612.2", "608.2b", "305.6", "611.2a");
            ruling!(
                "Crystal Spray",
                "You choose the words to change on resolution"
            );
            ruling!("Crystal Spray", "It can’t change a word to the same word");
            ruling!(
                "Crystal Spray",
                "Forest can be changed to Island so it produces blue mana"
            );
            ruling!(
                "Crystal Spray",
                "Changing the text of a spell will not allow you to change the targets"
            );
            // A permanent's color word: protection from black becomes protection from red.
            let knight = t.battlefield(P1, "White Knight");
            let card = t.graveyard(P1, "White Knight");
            spray(t, knight, "black", "red");
            offers(t, &[obj(knight)], &[obj(card), pl(P1)]);
            let giant = t.battlefield(P1, "Hill Giant");
            let shock = casts(t, P0, "Shock", &[obj(giant)]);
            offers(t, &[obj(giant)], &[obj(knight)]);
            casts(t, P0, "Doom Blade", &[obj(giant)]);
            offers(t, &[obj(giant), obj(knight)], &[]);
            // A spell's color word: "nonblack" becomes "nonred", and red Hill Giant is an
            // illegal target.
            let blade = *t.g.stack.last().unwrap();
            spray(t, blade, "black", "red");
            offers(t, &[obj(blade), obj(shock), obj(giant)], &[]);
            t.resolve();
            assert!(t.on_battlefield(giant));
            assert!(t.in_graveyard(P0, "Doom Blade"));
            assert_eq!(t.stack_len(), 1);
            t.resolve_all();
            assert_eq!(damage(t, giant), 2);
            // A basic land type.
            let forest = t.battlefield(P0, "Forest");
            let other = t.battlefield(P0, "Forest");
            spray(t, forest, "Forest", "Island");
            t.g.recompute();
            for (l, sub, not) in [(forest, "Island", "Forest"), (other, "Forest", "Island")] {
                let c = &t.obj_now(l).chars;
                assert!(c.has_subtype(sub) && !c.has_subtype(not));
                assert_eq!(c.name, "Forest", "not its name");
            }
            t.g.untap(forest);
            t.activate(P0, forest, 0, &[]).unwrap();
            assert_eq!((pool(t, ManaType::U), pool(t, ManaType::G)), (1, 0));
            after_turn(t);
            assert!(t.obj_now(forest).chars.has_subtype("Forest"));
            casts(t, P0, "Shock", &[pl(P1)]);
            offers(t, &[obj(knight)], &[]);
            casts(t, P0, "Doom Blade", &[obj(giant)]);
            offers(t, &[obj(giant)], &[obj(knight)]);
        }),
    ]);
}

#[test]
fn vg5_modal_counterspells() {
    cr!("700.2", "700.2a", "701.6a");
    cases(&[
        ("Twist Reality", |t, n| {
            // "Choose one — • Counter target spell. • Manifest dread."
            cr!("701.62a", "708.2a");
            flash(t, P1);
            let giant = casts(t, P1, "Hill Giant", &[]);
            let opt = casts(t, P1, "Opt", &[]);
            let perm = t.battlefield(P1, "Hill Giant");
            let lib = t.library_size(P0);
            let c = pay(t, P0, n);
            t.cast(P0, c).modes(&[0]).target(giant).go();
            assert_eq!(mode_bounds(t), (1, 1), "choose one");
            offers(t, &[obj(giant), obj(opt)], &[obj(perm)]);
            t.resolve();
            assert_eq!(t.zone(giant), Zone::Graveyard(P1));
            assert_eq!(t.library_size(P0), lib, "one mode");
            t.resolve_all();
            assert_eq!(t.zone(opt), Zone::Graveyard(P1));
            // The second mode: the top two cards, one manifested and one put into the
            // graveyard.
            let deep = t.library_top(P0, "Opt");
            let second = t.library_top(P0, "Hill Giant");
            let first = t.library_top(P0, "Opt");
            t.answer_choose(P0, &[obj(second)]);
            let c = pay(t, P0, n);
            t.cast(P0, c).modes(&[1]).go();
            t.resolve_all();
            assert_eq!(last_choice(t), (P0, 1, 1));
            let o = last_offered(t);
            assert!(o.len() == 2 && o.contains(&obj(first)) && o.contains(&obj(second)));
            assert_eq!(t.zone(first), Zone::Graveyard(P0));
            assert_eq!(top(t, P0), deep);
            assert!(t.on_battlefield(second));
            assert!(t.obj_now(second).face_down);
            assert_eq!(t.obj_now(second).controller, P0);
            assert_eq!(pt(t, second), (2, 2));
            assert_eq!(t.obj_now(second).chars.name.as_str(), "");
            assert!(!kw(t, second, KeywordKind::Ward), "manifested, not cloaked");
        }),
        ("Change the Equation", |t, n| {
            // "Choose one — • Counter target spell with mana value 2 or less. • Counter target
            // red or green spell with mana value 6 or less."
            cr!("202.3e");
            ruling!(
                "Change the Equation",
                "use the value chosen for X when calculating that spell’s mana value"
            );
            flash(t, P1);
            let mut cast = |s: &str| casts(t, P1, s, &[]);
            let bears = cast("Grizzly Bears");
            let armodon = cast("Trained Armodon");
            let sprite = cast("Cloud Sprite");
            let six = cast("Colossal Dreadmaw");
            let red = cast("Shivan Dragon");
            let seven = cast("Krosan Tusker");
            let blue = cast("Air Elemental");
            tap_out(t, P1);
            let mut blaze = |x: i64| {
                mana(t, P1, "RCC");
                let c = t.hand(P1, "Blaze");
                let s = t.cast(P1, c).x(x).target(P0).go();
                tap_out(t, P1);
                s
            };
            let (one, two) = (blaze(1), blaze(2));
            let c = pay(t, P0, n);
            t.cast(P0, c).modes(&[0]).target(one).go();
            assert_eq!(mode_bounds(t), (1, 1), "choose one");
            offers(
                t,
                &[obj(bears), obj(sprite), obj(one)],
                &[obj(armodon), obj(two), obj(six)],
            );
            t.resolve();
            assert_eq!(t.zone(one), Zone::Graveyard(P1));
            assert_eq!(t.zone(two), Zone::Stack);
            for s in [red, six] {
                let c = pay(t, P0, n);
                t.cast(P0, c).modes(&[1]).target(s).go();
                let left = if s == red { vec![obj(red)] } else { vec![] };
                let yes = [obj(bears), obj(armodon), obj(two), obj(six)];
                offers(
                    t,
                    &[&yes[..], &left].concat(),
                    &[obj(sprite), obj(seven), obj(blue)],
                );
                t.resolve();
                assert_eq!(t.zone(s), Zone::Graveyard(P1));
            }
            t.resolve_all();
            for s in [bears, armodon, sprite, seven, blue] {
                assert!(t.on_battlefield(s));
            }
            assert_eq!(lives(t, 1), [18]);
        }),
        ("Decisive Denial", |t, n| {
            // "Choose one — • Target creature you control fights target creature you don't
            // control. • Counter target noncreature spell unless its controller pays {3}."
            cr!("701.14a", "118.12a");
            let mine = t.battlefield(P0, "Colossal Dreadmaw");
            let theirs = t.battlefield(P1, "Wall of Stone");
            let angel = t.battlefield(P1, "Serra Angel");
            let axe = t.battlefield(P0, "Bonesplitter");
            cast_modes(t, n, &[0], &[obj(mine), obj(angel)]);
            assert_eq!(mode_bounds(t), (1, 1), "choose one");
            let ts = target_choices(t, P0);
            assert_eq!(ts.len(), 2);
            assert_eq!(ts[0], [obj(mine)], "not {axe:?}");
            assert_eq!(ts[1], [obj(theirs), obj(angel)]);
            assert_eq!(t.zone(angel), Zone::Graveyard(P1), "6 damage");
            assert_eq!(damage(t, mine), 4);
            assert_eq!(damage(t, theirs), 0);
            // The second mode: P1 pays, doesn't, can't.
            for (lands, pays) in [("CCC", true), ("CCC", false), ("CC", true)] {
                let mut t = TestGame::new(2);
                for p in [P0, P1] {
                    t.battlefield(p, "Wall of Stone");
                }
                flash(&mut t, P1);
                let giant = casts(&mut t, P1, "Hill Giant", &[]);
                let opt = casts(&mut t, P1, "Glorious Anthem", &[]);
                let l = mana(&mut t, P1, lands);
                let c = pay(&mut t, P0, n);
                t.cast(P0, c).modes(&[1]).target(opt).go();
                assert_eq!(mode_bounds(&t), (1, 1), "though both could be chosen");
                offers(&t, &[obj(opt)], &[obj(giant)]);
                t.answer_yes(P1, pays);
                t.resolve();
                let paid = lands.len() == 3 && pays;
                assert_eq!(yes_nos(&t, P1), usize::from(lands.len() == 3));
                assert!(l.iter().all(|x| tapped(&t, *x) == paid));
                let after = if paid {
                    Zone::Stack
                } else {
                    Zone::Graveyard(P1)
                };
                assert_eq!(t.zone(opt), after);
                assert_eq!(t.zone(giant), Zone::Stack);
            }
        }),
        ("Riverwalk Technique", |t, n| {
            // "Choose one — • The owner of target nonland permanent puts it on their choice of
            // the top or bottom of their library. • Counter target noncreature spell."
            cr!("400.3", "608.2d");
            for bottom in [false, true] {
                let mut t = TestGame::new(2);
                let axe = t.battlefield(P0, "Bonesplitter");
                let land = t.battlefield(P1, "Forest");
                // P0 controls it, P1 owns it.
                let giant = t.battlefield(P0, "Hill Giant");
                owned_by(&mut t, giant, P1);
                let lib = t.library_size(P1);
                let c = pay(&mut t, P0, n);
                t.cast(P0, c).modes(&[0]).target(giant).go();
                assert_eq!(mode_bounds(&t), (1, 1), "choose one");
                offers(&t, &[obj(axe), obj(giant)], &[obj(land)]);
                let from = t.asked().len();
                t.answer(P1, DecisionKind::Option, Answer::Index(bottom.into()));
                t.resolve_all();
                let asked = t.asked()[from..].to_vec();
                assert_eq!(asked.len(), 1, "one choice: {asked:?}");
                assert_eq!(asked[0].0, P1, "its owner's");
                assert_eq!(t.library_size(P1), lib + 1);
                let l = &t.g.player(P1).library;
                let at = if bottom { l[0] } else { *l.last().unwrap() };
                assert_eq!(at, t.g.current(giant), "bottom: {bottom}");
            }
            t.battlefield(P1, "Sol Ring");
            flash(t, P1);
            let giant = casts(t, P1, "Hill Giant", &[]);
            let myr = casts(t, P1, "Darksteel Myr", &[]);
            let axe = casts(t, P1, "Bonesplitter", &[]);
            let opt = casts(t, P1, "Opt", &[]);
            let c = pay(t, P0, n);
            t.cast(P0, c).modes(&[1]).target(axe).go();
            assert_eq!(mode_bounds(t), (1, 1), "though both could be chosen");
            offers(t, &[obj(axe), obj(opt)], &[obj(giant), obj(myr)]);
            t.resolve();
            assert_eq!(t.zone(axe), Zone::Graveyard(P1));
            assert_eq!(t.stack_len(), 3);
        }),
        ("Bar the Gate", |t, n| {
            // "Counter target creature or planeswalker spell. Venture into the dungeon."
            cr!("701.49a", "701.49b", "309.4");
            ruling!(
                "Bar the Gate",
                "Moving into a dungeon room will cause its room ability to trigger"
            );
            const MINE: &str = "Lost Mine of Phandelver";
            for d in [MINE, "Tomb of Annihilation"] {
                t.custom(P0, (*card(d)).clone(), Zone::Outside(P0));
            }
            let at = |t: &TestGame, p: PlayerId| {
                dungeons::marker(&t.g, p).map(|(d, r)| (t.obj_now(d).chars.name.to_string(), r))
            };
            flash(t, P1);
            let giant = casts(t, P1, "Hill Giant", &[]);
            let jace = casts(t, P1, "Jace Beleren", &[]);
            let ench = casts(t, P1, "Glorious Anthem", &[]);
            casts(t, P0, n, &[obj(giant)]);
            offers(t, &[obj(giant), obj(jace)], &[obj(ench)]);
            t.answer(P0, DecisionKind::Option, Answer::Index(0));
            t.resolve();
            assert_eq!(t.zone(giant), Zone::Graveyard(P1));
            assert_eq!(last_options(t), [MINE, "Tomb of Annihilation"]);
            assert_eq!(at(t, P0), Some((MINE.to_string(), 0)));
            assert_eq!(at(t, P1), None);
            assert_eq!(scries(t), Vec::<usize>::new());
            t.resolve();
            assert_eq!(scries(t), vec![1], "Cave Entrance — Scry 1");
            // A second one moves on: to Goblin Lair or Mine Tunnels.
            casts(t, P0, n, &[obj(jace)]);
            t.answer(P0, DecisionKind::Option, Answer::Index(0));
            t.resolve();
            assert_eq!(t.zone(jace), Zone::Graveyard(P1));
            assert_eq!(last_options(t).len(), 2);
            assert_eq!(at(t, P0), Some((MINE.to_string(), 1)));
            t.resolve();
            assert_eq!(tokens(t, P0, "Goblin").len(), 1, "Goblin Lair");
            // The spell can't be countered: P0 ventures all the same.
            let mut t = TestGame::new(2);
            t.custom(P0, (*card(MINE)).clone(), Zone::Outside(P0));
            flash(&mut t, P1);
            let tyrant = casts(&mut t, P1, "Carnage Tyrant", &[]);
            casts(&mut t, P0, n, &[obj(tyrant)]);
            t.resolve();
            assert_eq!(t.zone(tyrant), Zone::Stack);
            assert_eq!(at(&t, P0), Some((MINE.to_string(), 0)));
        }),
    ]);
}
