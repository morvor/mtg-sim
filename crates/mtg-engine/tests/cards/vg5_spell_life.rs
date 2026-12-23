//! Structure-coverage tests (item `verified-gap-5`): instants and sorceries that gain or
//! lose life — counts ("for each ...", domain, the greatest mana value), conditional and
//! modal life, counterspells and pumps with a life rider — each alone keeping a round-trip
//! card from being verified. Each case casts its card and checks every effect, a decoy for
//! every target restriction, filter and condition, and the end of every duration.

use super::structure_activated_2::act;
use super::vg5_common::*;
use super::vg5_costs_common::target_bounds;
use mtg_engine::decision::{Answer, Decision};
use mtg_engine::keywords::KeywordKind;
use mtg_engine::object::Zone;
use mtg_engine::testing::*;
use mtg_engine::turn::Step;
use mtg_engine::types::subtype_lists;
use mtg_engine::*;

use KeywordKind as K;

/// Both players' life totals.
fn lives(t: &TestGame) -> (i32, i32) {
    (t.life(P0), t.life(P1))
}

fn graveyard_n(t: &mut TestGame, p: PlayerId, name: &str, n: usize) {
    for _ in 0..n {
        t.graveyard(p, name);
    }
}

/// The top object of the stack.
fn top_of_stack(t: &TestGame) -> ObjectId {
    *t.g.stack.last().expect("the stack is empty")
}

#[test]
fn spell_life_counts() {
    cr!("608.2h", "119.3", "109.2");
    cases(&[
        // "Any number of target players each gain life equal to the greatest mana value among
        // permanents you control."
        ("Reward the Faithful", |t, n| {
            cr!("202.3", "601.2c");
            let game = |t: &mut TestGame, targets: &[Entity]| {
                *t = TestGame::new(3);
                t.battlefield(P0, "Gilded Lotus");
                t.battlefield(P0, "Hill Giant");
                t.battlefield(P0, "Mind Stone");
                t.battlefield(P1, "Vizzerdrix");
                t.hand(P0, "Vizzerdrix");
                let c = pay(t, P0, n);
                t.cast(P0, c).targets(targets).go();
                t.resolve_all();
                [t.life(P0), t.life(P1), t.life(P2)]
            };
            assert_eq!(game(t, &[pl(P0), pl(P2)]), [25, 20, 25], "Gilded Lotus's 5");
            offers(t, &[pl(P0), pl(P1), pl(P2)], &[]);
            assert_eq!(
                game(t, &[pl(P1)]),
                [20, 25, 20],
                "your permanents, for P1 too"
            );
            assert_eq!(game(t, &[pl(P0), pl(P1), pl(P2)]), [25, 25, 25]);
            assert_eq!(game(t, &[]), [20, 20, 20], "no targets");
        }),
        // "Choose a creature type. You gain 2 life for each permanent you control of that
        // type."
        ("Luminescent Rain", |t, n| {
            cr!("205.3m");
            ruling!("Luminescent Rain", "Note that this spell counts the number of permanents you control of the chosen type, not just the number of creatures you control. It will also take your kindred permanents of the chosen type into account.");
            t.battlefield(P0, "Canyon Minotaur");
            t.battlefield(P0, "Canyon Minotaur");
            t.battlefield(P0, "Obsidian Battle-Axe");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Canyon Minotaur");
            t.hand(P0, "Canyon Minotaur");
            let types = &subtype_lists().creature;
            let i = types.iter().position(|s| s == "Warrior").unwrap();
            t.answer(P0, DecisionKind::Option, Answer::Index(i));
            cast_resolve(t, P0, n, &[]);
            let o = last_options(t);
            assert_eq!(o[i], "Warrior");
            for s in ["Bear", "Kithkin", "Time Lord"] {
                assert!(o.iter().any(|x| x == s), "{s} can be chosen");
            }
            for s in ["Equipment", "Forest", "Aura", "Jace"] {
                assert!(!o.iter().any(|x| x == s), "{s} isn't a creature type");
            }
            assert_eq!(lives(t), (26, 20), "two creatures and a kindred artifact");
        }),
        // "Target player gains 4 life, then gains 4 life for each card named Life Burst in
        // each graveyard."
        ("Life Burst", |t, n| {
            graveyard_n(t, P0, n, 1);
            graveyard_n(t, P1, n, 2);
            graveyard_n(t, P0, "Healing Salve", 3);
            t.exile(P0, n);
            cast_resolve(t, P0, n, &[pl(P1)]);
            offers(t, &[pl(P0), pl(P1)], &[]);
            assert_eq!(lives(t), (20, 36), "4, then 4 for each of three");
            // The first one is in the graveyard now.
            cast_resolve(t, P0, n, &[pl(P0)]);
            assert_eq!(lives(t), (40, 36), "4, then 4 for each of four");
            let mut t2 = TestGame::new(2);
            cast_resolve(&mut t2, P0, n, &[pl(P0)]);
            assert_eq!(
                lives(&t2),
                (24, 20),
                "it isn't in a graveyard as it resolves"
            );
        }),
        // "Target player loses 1 life for each tapped artifact they control."
        ("Burden of Greed", |t, n| {
            for name in ["Sol Ring", "Memnite", "Mind Stone", "Grizzly Bears"] {
                let id = t.battlefield(P1, name);
                t.g.tap(id);
            }
            t.battlefield(P1, "Sol Ring");
            let r = t.battlefield(P0, "Sol Ring");
            t.g.tap(r);
            cast_resolve(t, P0, n, &[pl(P1)]);
            offers(t, &[pl(P0), pl(P1)], &[]);
            assert_eq!(
                lives(t),
                (20, 17),
                "an untapped one, a creature, and yours don't"
            );
            cast_resolve(t, P0, n, &[pl(P0)]);
            assert_eq!(lives(t), (19, 17));
        }),
        // "Domain — Target player loses X life and you gain X life, where X is the number of
        // basic land types among lands you control."
        ("Exotic Disease", |t, n| {
            cr!("305.6");
            ruling!("Exotic Disease", "Domain abilities count the number of basic land types among lands you control, not how many lands you control or how many of any type.");
            ruling!(
                "Exotic Disease",
                "Land types other than basic land types (such as Desert)"
            );
            t.battlefield(P0, "Badlands");
            t.lands(P0, "Forest", 2);
            t.battlefield(P0, "Desert");
            t.battlefield(P1, "Island");
            t.battlefield(P1, "Plains");
            cast_resolve(t, P0, n, &[pl(P1)]);
            offers(t, &[pl(P0), pl(P1)], &[]);
            assert_eq!(lives(t), (23, 17), "Swamp, Mountain and Forest");
            t.battlefield(P0, "Island");
            cast_resolve(t, P0, n, &[pl(P1)]);
            assert_eq!(lives(t), (27, 13));
        }),
        // "Target player reveals their hand. You gain life equal to the number of cards in
        // that player's hand."
        ("Search Warrant", |t, n| {
            cr!("701.20a");
            let revealed = |t: &TestGame, c: &str| {
                t.g.log
                    .iter()
                    .any(|l| l.text.contains("reveals") && l.text.contains(c))
            };
            for c in ["Grizzly Bears", "Hill Giant", "Forest"] {
                t.hand(P1, c);
            }
            t.hand(P0, "Muck Rats");
            cast_resolve(t, P0, n, &[pl(P1)]);
            offers(t, &[pl(P0), pl(P1)], &[]);
            assert_eq!(lives(t), (23, 20));
            for c in ["Grizzly Bears", "Hill Giant", "Forest"] {
                assert!(revealed(t, c), "{c} was revealed");
            }
            assert!(!revealed(t, "Muck Rats"), "not your hand");
            assert_eq!((t.hand_size(P1), t.hand_size(P0)), (3, 1), "the cards stay");
            ruling!("Search Warrant", "If you target yourself with this spell, you must reveal your entire hand to the other players just as any other player would.");
            t.hand(P0, "Vizzerdrix");
            cast_resolve(t, P0, n, &[pl(P0)]);
            assert!(revealed(t, "Muck Rats") && revealed(t, "Vizzerdrix"));
            assert_eq!(lives(t), (25, 20), "your two cards");
        }),
        // "Domain — You gain 2 life for each basic land type among lands you control."
        ("Wandering Stream", |t, n| {
            cr!("305.6");
            ruling!("Wandering Stream", "Domain abilities count the number of basic land types among lands you control, not how many lands you control or how many of any type.");
            ruling!(
                "Wandering Stream",
                "Land types other than basic land types (such as Desert)"
            );
            t.battlefield(P0, "Desert");
            t.lands(P0, "Forest", 2);
            t.battlefield(P1, "Island");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(lives(t), (22, 20), "Forest only");
            t.battlefield(P0, "Badlands");
            t.battlefield(P0, "Swamp");
            cast_resolve(t, P0, n, &[]);
            assert_eq!(lives(t), (28, 20), "Forest, Swamp and Mountain");
        }),
        // "You gain 3 life for each black creature target opponent controls."
        ("Starlight", |t, n| {
            cr!("115.1");
            *t = TestGame::new(3);
            t.battlefield(P1, "Scathe Zombies");
            t.battlefield(P1, "Hellhole Flailer");
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Bitterblossom");
            t.battlefield(P0, "Scathe Zombies");
            t.battlefield(P2, "Scathe Zombies");
            cast_resolve(t, P0, n, &[pl(P1)]);
            offers(t, &[pl(P1), pl(P2)], &[pl(P0)]);
            assert_eq!(
                lives(t),
                (26, 20),
                "a black and a black and red creature; not a green one, a black enchantment, or \
                 another player's"
            );
            assert_eq!(t.life(P2), 20);
        }),
        // "You gain 1 life for each tapped artifact, creature, and land you control."
        ("Toil to Renown", |t, n| {
            for name in [
                "Swiftfoot Boots",
                "Cobbled Wings",
                "Grizzly Bears",
                "Memnite",
                "Bitterblossom",
            ] {
                let id = t.battlefield(P0, name);
                t.g.tap(id);
                let theirs = t.battlefield(P1, name);
                t.g.tap(theirs);
                t.battlefield(P0, name);
            }
            t.battlefield(P0, "Forest");
            let l = t.battlefield(P0, "Island");
            t.g.tap(l);
            cast_resolve(t, P0, n, &[]);
            let tapped_lands = 3;
            assert_eq!(
                (untapped(t, P0, "Forest"), untapped(t, P0, "Wastes")),
                (1, 0),
                "the spell's two lands were tapped, and the Island"
            );
            // Two artifacts, a creature, and an artifact creature (once); no enchantment.
            assert_eq!(lives(t), (20 + 4 + tapped_lands, 20));
        }),
    ]);
}

#[test]
fn spell_life_riders() {
    cr!("608.2c", "119.3", "115.1");
    cases(&[
        // "Spell mastery — If there are two or more instant and/or sorcery cards in your
        // graveyard, you gain 2 life." (after "Destroy target creature.")
        ("Unholy Hunger", |t, n| {
            ruling!("Unholy Hunger", "The spell itself won’t count because it’s still on the stack as you make this check.");
            t.graveyard(P0, "Lightning Bolt");
            t.graveyard(P0, "Grizzly Bears");
            graveyard_n(t, P1, "Lightning Bolt", 2);
            let x = t.battlefield(P1, "Hill Giant");
            let ring = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(x)]);
            offers(t, &[obj(x)], &[obj(ring)]);
            assert!(!t.on_battlefield(x));
            assert_eq!(lives(t), (20, 20), "one instant card in your graveyard");
            let mut t2 = TestGame::new(2);
            t2.graveyard(P0, "Lightning Bolt");
            t2.graveyard(P0, "Divination");
            let x = t2.battlefield(P1, "Hill Giant");
            cast_resolve(&mut t2, P0, n, &[obj(x)]);
            assert!(!t2.on_battlefield(x));
            assert_eq!(lives(&t2), (22, 20), "an instant and a sorcery card");
        }),
        // "Put target creature on the bottom of its owner's library. You lose 2 life unless
        // you control a Villain."
        ("The Spot's Portal", |t, n| {
            cr!("400.3");
            // P1's creature, controlled by P0; P1 controls a Villain.
            let x = t.battlefield(P1, "Hill Giant");
            on(t, "Control Magic", x);
            t.battlefield(P1, "Kingpin's Enforcers");
            let ring = t.battlefield(P1, "Sol Ring");
            let sizes = (t.library_size(P0), t.library_size(P1));
            cast_resolve(t, P0, n, &[obj(x)]);
            offers(t, &[obj(x)], &[obj(ring)]);
            assert_eq!(
                (t.library_size(P0), t.library_size(P1)),
                (sizes.0, sizes.1 + 1)
            );
            let bottom = t.g.player(P1).library[0];
            assert_eq!(bottom, t.g.current(x), "the bottom of its owner's library");
            assert_eq!(lives(t), (18, 20), "an opponent's Villain");
            // You control a Villain.
            let v = t.battlefield(P0, "Kingpin's Enforcers");
            let y = t.battlefield(P1, "Hill Giant");
            cast_resolve(t, P0, n, &[obj(y)]);
            assert_eq!(t.g.player(P1).library[0], t.g.current(y));
            assert_eq!(lives(t), (18, 20));
            // It's checked after the creature is gone.
            cast_resolve(t, P0, n, &[obj(v)]);
            assert_eq!(t.g.player(P0).library[0], t.g.current(v));
            assert_eq!(lives(t), (16, 20), "your only Villain left first");
        }),
        // "Tap X target artifacts, creatures, and/or lands. You lose X life."
        ("Malicious Advice", |t, n| {
            cr!("107.3a", "701.26a");
            let a = t.battlefield(P1, "Sol Ring");
            let c = t.battlefield(P1, "Hill Giant");
            let l = t.battlefield(P1, "Forest");
            let spare = t.battlefield(P1, "Forest");
            let e = t.battlefield(P1, "Glorious Anthem");
            let j = t.battlefield(P1, "Jace Beleren");
            let s = pay(t, P0, n);
            t.lands(P0, "Wastes", 3);
            t.cast(P0, s).x(3).targets(&[obj(a), obj(c), obj(l)]).go();
            assert_eq!(untapped(t, P0, "Wastes"), 0, "{{X}} was paid");
            t.resolve_all();
            offers(t, &[obj(a), obj(c), obj(l), obj(spare)], &[obj(e), obj(j)]);
            assert_eq!(target_bounds(t), (3, 3), "X targets, no fewer");
            assert!([a, c, l].iter().all(|i| tapped(t, *i)) && !tapped(t, spare));
            assert_eq!(lives(t), (17, 20));
        }),
        // "Target creature gets +2/+2 and gains flying until end of turn. If it's a Spider,
        // you gain 2 life."
        ("Thwip!", |t, n| {
            cr!("514.2", "702.9b");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Grizzly Bears");
            let s = t.battlefield(P1, "Hitchclaw Recluse");
            let ring = t.battlefield(P0, "Sol Ring");
            let ground = t.battlefield(P1, "Hill Giant");
            cast_resolve(t, P0, n, &[obj(a)]);
            offers(t, &[obj(a), obj(b), obj(s)], &[obj(ring)]);
            assert_eq!((pt(t, a), pt(t, b)), ((4, 4), (2, 2)));
            assert_eq!(lives(t), (20, 20), "a Bear");
            cast_resolve(t, P0, n, &[obj(s)]);
            assert_eq!(pt(t, s), (3, 6));
            assert!(kw(t, s, K::Flying));
            assert_eq!(lives(t), (22, 20), "a Spider, whoever controls it");
            declared(t, &[a, b]);
            assert!(
                !t.g.can_block(ground, a) && t.g.can_block(ground, b),
                "flying"
            );
            after_turn(t);
            assert_eq!((pt(t, a), pt(t, s)), ((2, 2), (1, 4)), "until end of turn");
            assert!(!kw(t, a, K::Flying) && !kw(t, s, K::Flying));
        }),
        // "Target opponent sacrifices a creature or planeswalker with the greatest mana value
        // among creatures and planeswalkers they control. You gain 2 life."
        ("Break Under Pressure", |t, n| {
            cr!("701.21a", "202.3");
            *t = TestGame::new(3);
            let a = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P1, "Canyon Minotaur");
            let small = t.battlefield(P1, "Grizzly Bears");
            let lotus = t.battlefield(P1, "Gilded Lotus");
            let mine = t.battlefield(P0, "Vizzerdrix");
            let other = t.battlefield(P2, "Vizzerdrix");
            t.answer_choose(P1, &[obj(b)]);
            cast_resolve(t, P0, n, &[pl(P1)]);
            offers(t, &[pl(P1), pl(P2)], &[pl(P0)]);
            let mut o = last_offered(t);
            o.sort_by_key(|e| *e != obj(a));
            assert_eq!(o, [obj(a), obj(b)], "tied for the greatest, among those");
            assert!(!t.on_battlefield(b));
            assert_eq!(t.zone(b), Zone::Graveyard(P1));
            assert!([a, small, lotus, mine, other]
                .iter()
                .all(|i| t.on_battlefield(*i)));
            assert_eq!(lives(t), (22, 20));
            // A planeswalker has the greatest mana value.
            let mut t2 = TestGame::new(2);
            let small = t2.battlefield(P1, "Grizzly Bears");
            let j = t2.battlefield(P1, "Jace Beleren");
            cast_resolve(&mut t2, P0, n, &[pl(P1)]);
            assert!(!t2.on_battlefield(j) && t2.on_battlefield(small));
            assert_eq!(lives(&t2), (22, 20));
        }),
        // "Target permanent you control gains hexproof and indestructible until end of turn.
        // You gain 2 life."
        ("Tamiyo's Safekeeping", |t, n| {
            cr!("702.11b", "702.12b", "514.2");
            let a = t.battlefield(P0, "Sol Ring");
            let b = t.battlefield(P0, "Mind Stone");
            let c = t.battlefield(P0, "Grizzly Bears");
            let theirs = t.battlefield(P1, "Sol Ring");
            cast_resolve(t, P0, n, &[obj(a)]);
            offers(t, &[obj(a), obj(b), obj(c)], &[obj(theirs)]);
            assert_eq!(lives(t), (22, 20));
            assert!(kw(t, a, K::Hexproof) && kw(t, a, K::Indestructible));
            assert!(!kw(t, b, K::Hexproof) && !kw(t, b, K::Indestructible));
            cast_resolve(t, P1, "Smash to Smithereens", &[obj(b)]);
            let o = target_choices(t, P1).pop().unwrap();
            assert!(o.contains(&obj(b)) && !o.contains(&obj(a)), "hexproof");
            kill(t, a);
            assert!(t.on_battlefield(a), "indestructible");
            after_turn(t);
            assert!(!kw(t, a, K::Hexproof));
            kill(t, a);
            assert!(!t.on_battlefield(a), "until end of turn");
        }),
        // "All creatures get -2/-2 until end of turn. If this spell's additional cost was paid,
        // whenever a creature dies this turn, you gain 1 life." ("As an additional cost to
        // cast this spell, you may waterbend {4}.")
        ("Ruinous Waterbending", |t, n| {
            cr!("701.67a", "601.2h", "603.7b", "611.2c", "514.2");
            ruling!("Ruinous Waterbending", "You can tap any untapped creature or artifact you control to pay a waterbend cost, even one you haven't controlled continuously since the beginning of your most recent turn.");
            let a = t.battlefield_sick(P0, "Hill Giant");
            let k = t.battlefield(P0, "Kami of Old Stone");
            t.battlefield(P0, "Grizzly Bears");
            t.battlefield(P1, "Grizzly Bears");
            t.battlefield(P1, "Grizzly Bears");
            let x = t.battlefield(P1, "Hill Giant");
            let wings = t.lands(P0, "Cobbled Wings", 2);
            let c = pay(t, P0, n);
            let helpers = [a, k, wings[0], wings[1]];
            t.answer_choose(P0, &helpers.map(obj));
            t.cast(P0, c).kicked(true).go();
            assert!(helpers.iter().all(|i| tapped(t, *i)), "waterbend {{4}}");
            t.resolve_all();
            assert_eq!((pt(t, a), pt(t, x), pt(t, k)), ((1, 1), (1, 1), (-1, 5)));
            assert!(t.named_on_battlefield("Grizzly Bears").is_empty());
            assert_eq!(
                lives(t),
                (23, 20),
                "three creatures died, whoever controlled them"
            );
            let late = t.battlefield(P1, "Hill Giant");
            assert_eq!(pt(t, late), (3, 3), "not on the battlefield as it resolved");
            kill(t, late);
            assert_eq!(lives(t), (24, 20), "whenever a creature dies this turn");
            kill(t, wings[0]);
            assert_eq!(lives(t), (24, 20), "not a creature");
            after_turn(t);
            assert_eq!((pt(t, a), pt(t, k)), ((3, 3), (1, 7)), "until end of turn");
            kill(t, x);
            assert_eq!(lives(t), (24, 20), "that turn only");
            // The additional cost isn't paid, though it could be.
            *t = TestGame::new(2);
            let a = t.battlefield(P0, "Hill Giant");
            t.battlefield(P1, "Grizzly Bears");
            let wings = t.lands(P0, "Cobbled Wings", 4);
            let c = pay(t, P0, n);
            t.cast(P0, c).kicked(false).go();
            assert!(wings.iter().all(|i| !tapped(t, *i)));
            t.resolve_all();
            assert_eq!(pt(t, a), (1, 1));
            assert!(t.named_on_battlefield("Grizzly Bears").is_empty());
            kill(t, a);
            assert_eq!(lives(t), (20, 20));
            // Three helpers and no other mana don't pay waterbend {4}: it isn't offered
            // (CR 118.3).
            cr!("118.3", "601.2b");
            *t = TestGame::new(2);
            let a = t.battlefield(P0, "Hill Giant");
            let wings = t.lands(P0, "Cobbled Wings", 2);
            let c = pay(t, P0, n);
            t.cast(P0, c).kicked(true).go();
            let asked = t.asked();
            assert!(!asked
                .iter()
                .any(|(_, d)| matches!(d, Decision::OptionalCost { .. })));
            assert!([a, wings[0], wings[1]].iter().all(|i| !tapped(t, *i)));
            t.resolve_all();
            assert_eq!(pt(t, a), (1, 1));
            kill(t, a);
            assert_eq!(lives(t), (20, 20), "the additional cost wasn't paid");
        }),
        // "Until end of turn, creatures you control get +2/+2 and gain menace and "Whenever
        // this creature attacks, you gain 1 life.""
        ("Root Manipulation", |t, n| {
            cr!("611.2c", "508.3a", "702.111b", "514.2");
            let a = t.battlefield(P0, "Grizzly Bears");
            let b = t.battlefield(P0, "Hill Giant");
            let ring = t.battlefield(P0, "Sol Ring");
            let x = t.battlefield(P1, "Horned Turtle");
            let y = t.battlefield(P1, "Horned Turtle");
            cast_resolve(t, P0, n, &[]);
            let late = t.battlefield(P0, "Grizzly Bears");
            assert_eq!((pt(t, a), pt(t, b)), ((4, 4), (5, 5)));
            assert_eq!((pt(t, late), pt(t, x)), ((2, 2), (1, 4)));
            for id in [late, x, ring] {
                assert!(!kw(t, id, K::Menace));
            }
            block(t, P1, &[(x, a)]);
            declared(t, &[a, b, late]);
            assert_eq!(lives(t), (22, 20), "one for each of the two");
            t.advance_to(P0, Step::DeclareBlockers);
            assert!(!t.g.is_blocking(x), "menace: one creature can't block");
            t.clear_answers();
            after_turn(t);
            assert_eq!((pt(t, a), pt(t, b)), ((2, 2), (3, 3)), "until end of turn");
            t.advance_to(P0, Step::Upkeep);
            let life = t.life(P0);
            block(t, P1, &[(x, a), (y, b)]);
            declared(t, &[a, b]);
            assert_eq!(t.life(P0), life);
            t.advance_to(P0, Step::DeclareBlockers);
            assert!(t.g.is_blocking(x), "no menace any more");
        }),
        // "Whenever a creature blocks this turn, its controller loses 1 life." (after "Destroy
        // target creature or planeswalker.")
        ("Mage Hunters' Onslaught", |t, n| {
            cr!("509.3a", "603.7b", "514.2");
            let j = t.battlefield(P1, "Jace Beleren");
            let ring = t.battlefield(P1, "Sol Ring");
            let a = t.battlefield(P0, "Kami of Old Stone");
            let x = t.battlefield(P1, "Horned Turtle");
            let y = t.battlefield(P1, "Horned Turtle");
            t.battlefield(P1, "Horned Turtle");
            cast_resolve(t, P0, n, &[obj(j)]);
            offers(t, &[obj(j), obj(x), obj(a)], &[obj(ring)]);
            assert!(!t.on_battlefield(j) && t.on_battlefield(x));
            block(t, P1, &[(x, a), (y, a)]);
            declared(t, &[a]);
            assert_eq!(lives(t), (20, 20), "attacking isn't blocking");
            t.advance_to(P0, Step::DeclareBlockers);
            t.resolve_all();
            assert!(t.g.is_blocking(x) && t.g.is_blocking(y));
            assert_eq!(lives(t), (20, 18), "1 for each blocking creature");
            after_turn(t);
            t.g.untap(a);
            declare(t, &[(x, pl(P0))]);
            block(t, P0, &[(a, x)]);
            t.advance_to(P1, Step::DeclareBlockers);
            t.resolve_all();
            assert!(t.g.is_blocking(a));
            assert_eq!(lives(t), (20, 18), "that turn only");
        }),
    ]);
}

#[test]
fn spell_life_charms_and_counterspells() {
    cr!("119.3", "115.1");
    cases(&[
        // "Choose one — / • Target creature gets +2/+2 until end of turn. / • Target creature
        // gets -1/-1 until end of turn. / • You gain 2 life."
        ("Umezawa's Charm", |t, n| {
            cr!("700.2", "514.2");
            let x = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P0, "Hill Giant");
            let ring = t.battlefield(P1, "Sol Ring");
            cast_modes(t, n, &[0], &[obj(b)]);
            offers(t, &[obj(x), obj(b)], &[obj(ring)]);
            assert_eq!((pt(t, b), pt(t, x)), ((5, 5), (3, 3)));
            cast_modes(t, n, &[1], &[obj(x)]);
            offers(t, &[obj(x), obj(b)], &[obj(ring)]);
            assert_eq!((pt(t, b), pt(t, x)), ((5, 5), (2, 2)));
            assert_eq!(lives(t), (20, 20));
            let asked = target_choices(t, P0).len();
            cast_modes(t, n, &[2], &[]);
            assert_eq!(lives(t), (22, 20));
            assert_eq!(target_choices(t, P0).len(), asked, "no target");
            after_turn(t);
            assert_eq!((pt(t, b), pt(t, x)), ((3, 3), (3, 3)), "until end of turn");
        }),
        // "Choose one — / • You gain 5 life. / • Counter target spell. / • Target creature gets
        // -2/-2 until end of turn."
        ("Dromar's Charm", |t, n| {
            cr!("700.2", "701.6a", "514.2");
            let x = t.battlefield(P1, "Hill Giant");
            let b = t.battlefield(P0, "Hill Giant");
            let ring = t.battlefield(P1, "Sol Ring");
            cast_modes(t, n, &[0], &[]);
            assert_eq!(lives(t), (25, 20));
            cast_modes(t, n, &[2], &[obj(x)]);
            offers(t, &[obj(x), obj(b)], &[obj(ring)]);
            assert_eq!((pt(t, x), pt(t, b)), ((1, 1), (3, 3)));
            let bolt = pay(t, P1, "Lightning Bolt");
            let s = t.cast(P1, bolt).target(P0).go();
            cast_modes(t, n, &[1], &[obj(s)]);
            offers(t, &[obj(s)], &[obj(x), obj(b)]);
            assert_eq!(t.zone(bolt), Zone::Graveyard(P1));
            assert_eq!(lives(t), (25, 20), "countered: no damage, and no life");
            after_turn(t);
            assert_eq!(pt(t, x), (3, 3), "until end of turn");
        }),
        // "Counter target artifact or enchantment spell. Its controller gains life equal to its
        // mana value."
        ("Illumination", |t, n| {
            cr!("701.6a", "202.3", "202.3e");
            t.set_step(P1, Step::PrecombatMain);
            t.battlefield(P1, "Sol Ring");
            let perm = t.battlefield(P1, "Cobbled Wings");
            // An artifact spell, with an instant and a creature spell on the stack.
            let l = pay(t, P1, "Gilded Lotus");
            let l = t.cast(P1, l).go();
            let g = pay(t, P1, "Zealous Guardian");
            let g = t.cast(P1, g).go();
            let b = pay(t, P1, "Lightning Bolt");
            let b = t.cast(P1, b).target(P0).go();
            cast_resolve(t, P0, n, &[obj(l)]);
            offers(t, &[obj(l)], &[obj(g), obj(b), obj(perm)]);
            assert_eq!(t.zone(l), Zone::Graveyard(P1));
            assert!(t.on_battlefield(g));
            assert_eq!(lives(t), (17, 25), "its controller; the Bolt resolved");
            // An enchantment spell.
            let e = pay(t, P1, "Glorious Anthem");
            let e = t.cast(P1, e).go();
            cast_resolve(t, P0, n, &[obj(e)]);
            assert_eq!(t.zone(e), Zone::Graveyard(P1));
            assert_eq!(lives(t), (17, 28));
            // X counts as what was chosen while the spell is on the stack.
            let p = pay(t, P1, "Briber's Purse");
            t.lands(P1, "Wastes", 4);
            let p = t.cast(P1, p).x(4).go();
            cast_resolve(t, P0, n, &[obj(p)]);
            assert_eq!(t.zone(p), Zone::Graveyard(P1));
            assert_eq!(lives(t), (17, 32));
        }),
        // "Counter target spell, activated ability, or triggered ability. Its controller loses
        // life equal to the number of creatures you control."
        ("Deny the Witch", |t, n| {
            cr!("701.6a", "113.9", "113.8", "608.2h");
            let mine: Vec<_> = (0..3).map(|_| t.battlefield(P0, "Grizzly Bears")).collect();
            let pinger = t.battlefield(P1, "Prodigal Sorcerer");
            // A spell.
            let bolt = pay(t, P1, "Lightning Bolt");
            let s = t.cast(P1, bolt).target(P0).go();
            cast_resolve(t, P0, n, &[obj(s)]);
            offers(t, &[obj(s)], &[obj(mine[0]), obj(pinger)]);
            assert_eq!(t.zone(bolt), Zone::Graveyard(P1));
            assert_eq!(lives(t), (20, 17), "the three creatures you control");
            // An activated ability.
            act(t, P1, pinger, "deals 1 damage", &[pl(P0)]).unwrap();
            let a = top_of_stack(t);
            cast_resolve(t, P0, n, &[obj(a)]);
            offers(t, &[obj(a)], &[obj(mine[0]), obj(pinger)]);
            assert_eq!(lives(t), (20, 14), "no damage");
            assert!(tapped(t, pinger), "its cost stays paid");
            // A triggered ability.
            kill(t, mine[0]);
            t.enter(P1, "Attended Knight");
            t.settle();
            assert_eq!(t.stack_len(), 1);
            let a = top_of_stack(t);
            cast_resolve(t, P0, n, &[obj(a)]);
            offers(t, &[obj(a)], &[obj(pinger)]);
            assert!(all_tokens(t, P1).is_empty(), "no Soldier");
            assert_eq!(lives(t), (20, 12), "two creatures now");
        }),
    ]);
}
